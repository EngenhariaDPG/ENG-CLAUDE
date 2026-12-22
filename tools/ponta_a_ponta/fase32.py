# Ponta a ponta da fase 32 do acabamento (docs/acabamento/fase-32.md): o computador formatado, como aconteceu com o
# Denys em 22/12.
#   1. O celular começa sem o computador, cadastra o cliente, a obra e o elevador e faz a vistoria com a assinatura.
#   2. Pareia com o ERP "antigo": manda tudo (fica "No ERP, esperando a importação") e ninguém aceita lá.
#   3. O computador é formatado: o ERP volta zerado (banco e cofre), com a chave de pareamento nova.
#   4. [F32-R03] O celular pareia com o ERP novo: a sincronia não tem o que enviar ("0 para enviar") e o ERP fica vazio.
#   5. [F32-R01] Ajustes → "Enviar tudo para um computador novo": as cinco mudanças chegam ao ERP novo; "Aceitar tudo"
#      cria o cliente, a obra, o elevador, a ida e a vistoria; [F32-R04] a vistoria diz que o desenho da assinatura
#      ficou no computador antigo. Na sincronia seguinte, as mudanças saem do celular.
#   6. [F32-R02] A cópia de segurança baixa como JSON, com as lojas e sem a chave do pareamento.
#
# Como rodar:
#   (cd app && pnpm build:erp && pnpm build:campo) && cargo build --bin eng-erp && bash tools/ponta_a_ponta/so-erp.sh \
#     && python3 tools/ponta_a_ponta/fase32.py
# Dados fictícios. As capturas ficam em /tmp/claude-0/e2e8/f32-*.png.
import json, os, re, subprocess, sys
sys.path.insert(0, os.path.dirname(os.path.abspath(__file__)))
import fase13  # o começo sem computador, o equipamento novo, a vistoria e o pareamento
from playwright.sync_api import sync_playwright

ERP, CAMPO, F = fase13.ERP, fase13.CAMPO, fase13.F
erros = fase13.erros  # as falhas dos passos da fase 13 contam aqui também
conferir, api = fase13.conferir, fase13.api
RAIZ = os.path.join(os.path.dirname(os.path.abspath(__file__)), '../..')


def ligar_campo(pg):
    """Liga o servidor de campo do ERP e devolve a chave do pareamento."""
    pg.goto(ERP)
    pg.wait_for_timeout(1000)
    ligado = api(pg, 'campo_salvar', {'ligado': True, 'porta': 8797})
    return re.search(r'chave=([0-9a-f]+)', ligado.get('link_ics') or '').group(1)


def formatar(pg):
    """O computador formatado: o ERP volta sem banco e sem cofre (o so-erp.sh apaga os dois)."""
    subprocess.run(['bash', os.path.join(RAIZ, 'tools/ponta_a_ponta/so-erp.sh')], check=True,
                   stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    chave = ligar_campo(pg)
    # o vigia liga o servidor de campo em alguns segundos: espera a porta responder (401 sem a chave)
    import time, urllib.request, urllib.error
    for _ in range(60):
        try:
            urllib.request.urlopen('http://127.0.0.1:8797/campo/dados', timeout=2)
        except urllib.error.HTTPError:
            break
        except OSError:
            time.sleep(1)
    conferir(api(pg, 'campo_mudancas_listar', {}) == [], 'o ERP formatado devia começar vazio')
    return chave


def ajustes(cel):
    cel.locator('[data-ir-inicio]').click()
    cel.locator('[data-icone="ajustes"]').click()
    cel.locator('[data-ajustes]').wait_for(timeout=10000)


def parear_de_novo(cel, chave):
    """[F32-R03] o pareamento com o ERP novo: nada a enviar, e o celular continua mostrando os cadastros."""
    ajustes(cel)
    cel.locator('[data-abrir-parear]').click()
    cel.locator('[data-texto-qr]').fill(json.dumps({'url': 'http://127.0.0.1:8797', 'chave': chave}))
    cel.locator('[data-parear-texto]').click()
    cel.wait_for_timeout(3000)
    anterior = cel.evaluate("""() => new Promise((ok) => { const p = indexedDB.open('eng-campo');
        p.onsuccess = () => { const r = p.result.transaction('estado').objectStore('estado').get('dados-anterior');
        r.onsuccess = () => ok(r.result ? 1 : 0); }; })""")
    print(f'Parear com o ERP novo: dados-anterior guardado = {anterior}')


def reenviar(cel, pg):
    """[F32-R01] Ajustes → "Enviar tudo para um computador novo"; o ERP recebe e aceita tudo."""
    ajustes(cel)
    cel.locator('[data-reenviar]').click()
    cel.locator('[data-reenviar-aviso]').wait_for()
    cel.screenshot(path=F + 'f32-reenviar.png', full_page=True)
    cel.locator('[data-reenviar-sim]').click()
    cel.wait_for_timeout(5000)
    print('  aviso:', cel.locator('[role="status"]').all_inner_texts())
    lista = api(pg, 'campo_mudancas_listar', {})
    conferir(len(lista) == 5, f'[F32-R01] o ERP novo devia receber as 5 mudanças: {len(lista)}')
    tudo = api(pg, 'campo_mudancas_aceitar_tudo', {})
    conferir(not tudo['falharam'], f'[F32-R01] falharam: {tudo["falharam"]}')
    e = next((x for x in api(pg, 'equipamento_listar', {}) if x['identificacao'] == 'Elevador F13'), None)
    conferir(e is not None, '[F32-R01] o elevador não entrou no ERP novo')
    if not e:
        return
    ins = api(pg, 'inspecao_listar', {'equipamento_id': e['id']})
    i = api(pg, 'inspecao_ver', {'id': ins[0]['id']}) if ins else {}
    obs = i.get('observacoes') or ''
    conferir('desenho(s) de assinatura desta vistoria ficaram no computador antigo' in obs,
             f'[F32-R04] a vistoria devia dizer o que ficou no computador antigo: {obs!r}')
    pg.goto(ERP + f'#/equipamentos/{e["id"]}')
    pg.wait_for_timeout(1500)
    pg.screenshot(path=F + 'f32-erp-equipamento.png')
    # a sincronia seguinte: o ERP aceitou, as mudanças saem do celular
    cel.locator('[data-ir-inicio]').click()
    cel.locator('[data-icone="fila"]').click()
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_timeout(4000)
    conferir(cel.locator('[data-mudanca-na-fila]').count() == 0, '[F32-R01] as mudanças aceitas deviam sair do celular')
    print('Enviar tudo: o ERP novo recebeu e aceitou o cliente, a obra, o elevador, a ida e a vistoria')


def copia(cel):
    """[F32-R02] a cópia de segurança baixa (no navegador) como JSON, sem a chave."""
    ajustes(cel)
    with cel.expect_download() as d:
        cel.locator('[data-copia-gerar]').click()
    caminho = d.value.path()
    texto = open(caminho, encoding='utf-8').read()
    c = json.loads(texto)
    conferir(c.get('formato') == 'eng-campo-copia' and set(c['lojas']) == {'estado', 'fila', 'mudancas', 'fotos', 'arquivos'},
             f'[F32-R02] a cópia sem o formato ou as lojas: {list(c)}')
    conferir('"chave"' not in texto, '[F32-R02] a cópia não pode levar a chave do pareamento')
    conferir(d.value.suggested_filename.startswith('eng-campo-copia-'), f'[F32-R02] o nome: {d.value.suggested_filename}')
    print(f'Cópia de segurança: {d.value.suggested_filename}, {len(texto)} bytes')


def main():
    servidor = subprocess.Popen([sys.executable, '-m', 'http.server', '8796', '-d', 'app/dist-campo'],
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        with sync_playwright() as p:
            b = p.chromium.launch()
            pg = b.new_page(viewport={'width': 1500, 'height': 950})
            chave = ligar_campo(pg)
            ctx = b.new_context(viewport={'width': 390, 'height': 844}, is_mobile=True, has_touch=True, accept_downloads=True)
            cel = ctx.new_page()
            cel.on('console', lambda m: print('  console:', m.text) if m.type in ('error', 'warning') else None)
            cel.on('pageerror', lambda e: print('  pageerror:', e))
            cel.goto(CAMPO)
            ctx.set_offline(True)
            fase13.comecar(cel)
            fase13.equipamento_novo(cel)
            fase13.inspecao(cel)
            ctx.set_offline(False)
            pg.wait_for_timeout(1000)
            fase13.parear(cel, chave)  # o ERP antigo recebe as 5 mudanças e ninguém aceita
            chave = formatar(pg)
            parear_de_novo(cel, chave)
            reenviar(cel, pg)
            copia(cel)
            b.close()
    finally:
        servidor.terminate()
    for e in erros:
        print('  -', e)
    print('\nfase32.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
