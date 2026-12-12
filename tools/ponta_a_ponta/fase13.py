# Ponta a ponta da fase 13 do acabamento (docs/acabamento/fase-13.md): o Eng Campo antes de parear.
#   [F13-R01] o Eng Campo novo, sem rede: "Começar sem o computador" com a empresa, o RT e o CREA; a lista avisa o modo
#             sem computador; "Para enviar" diz que o envio começa ao parear; o relatório do celular leva a empresa e o RT.
#   [F13-R02] o equipamento novo com o modelo pronto do elevador como tipo; a inspeção segue as perguntas e a assinatura
#             obrigatória do pronto; depois de parear e o ERP aceitar, o pronto do elevador some da escolha.
#   [F13-R03] ao parear, o celular manda tudo sozinho; no ERP, "Aceitar tudo" cria o modelo e o tipo do pronto, o
#             equipamento fica nesse tipo e a inspeção com o modelo dele.
#
# Como rodar (o ERP zerado):
#   (cd app && pnpm build:erp && pnpm build:campo) && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase13.py
# Dados fictícios. As capturas ficam em /tmp/claude-0/e2e8/f13-*.png.
import json, os, re, subprocess, sys
from playwright.sync_api import sync_playwright

# os modelos prontos que o Eng Campo leva (a contagem segue a lista: a fase 20 pôs a grua, F20-R02)
PRONTOS = json.load(open(os.path.join(os.path.dirname(os.path.abspath(__file__)), '../../app/src/erp/gerado/modelos_prontos.json')))

ERP = 'http://127.0.0.1:8799/'
CAMPO = 'http://127.0.0.1:8796/campo.html'
F = '/tmp/claude-0/e2e8/'
PRONTO = 'elevador_cremalheira'
TIPO_DO_PRONTO = '-104'  # o quarto pronto (prontos.ts: -101 - posição)
erros = []


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)

def ir_equipamentos(cel):
    """Fase 15: o Eng Campo abre na tela de ícones; a lista dos equipamentos fica no ícone Equipamentos."""
    cel.locator('[data-ir-inicio]').click()
    cel.locator('[data-icone="equipamentos"]').click()
    cel.locator('[data-lista]').wait_for(timeout=15000)



def api(pg, cmd, args=None):
    """Chama um comando do ERP aberto na página (o mesmo caminho da tela)."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args or {}])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def assinar(cel, papel, nome):
    """A assinatura com o dedo: um traço no quadro, o nome e "Guardar a assinatura"."""
    a = cel.locator(f'[data-assinatura="{papel}"]')
    a.locator('input[aria-label="Nome de quem assina"]').fill(nome)
    quadro = a.locator('canvas')
    quadro.scroll_into_view_if_needed()
    c = quadro.bounding_box()
    cel.mouse.move(c['x'] + 20, c['y'] + c['height'] / 2)
    cel.mouse.down()
    for k in range(1, 12):
        cel.mouse.move(c['x'] + 20 + k * 20, c['y'] + c['height'] / 2 + (12 if k % 2 else -12))
    cel.mouse.up()
    a.locator('[data-guardar-assinatura]').click()
    a.locator('img').wait_for(timeout=10000)


def comecar(cel):
    """[F13-R01] o primeiro uso sem o computador."""
    cel.locator('[data-sem-computador]').wait_for(timeout=15000)
    cel.locator('[data-inicio-empresa]').fill('Inspeções Exemplo da Fase 13')
    cel.locator('[data-inicio-rt]').fill('Eng. Fulano de Tal')
    cel.locator('[data-inicio-crea]').fill('MG-000000/D')
    cel.screenshot(path=F + 'f13-comecar.png')
    cel.locator('[data-comecar-sem-computador]').click()
    cel.locator('[data-modo-sem-computador]').wait_for(timeout=10000)
    print('Começar sem o computador: a lista no modo sem computador')


def equipamento_novo(cel):
    """[F13-R02] o cliente, a obra e o elevador novos, com o modelo pronto como tipo."""
    ir_equipamentos(cel)
    cel.locator('[data-novo-equipamento-abrir]').click()
    tipos = cel.locator('[data-tipos-prontos] option')
    conferir(tipos.count() == len(PRONTOS), f'[F13-R02] os prontos deviam estar no tipo: {tipos.count()}')
    cel.locator('[data-cliente]').select_option('novo')
    cel.locator('[data-cliente-novo]').fill('Locadora Exemplo da Fase 13')
    cel.locator('[data-tipo]').select_option(TIPO_DO_PRONTO)
    cel.locator('[data-identificacao]').fill('Elevador F13')
    cel.locator('[data-obra-escolha]').select_option('nova')
    cel.locator('[data-novo-equipamento] [data-obra-nome], [data-novo-equipamento] input[placeholder*="obra" i]').first.fill('Residencial Exemplo da Fase 13')
    cel.screenshot(path=F + 'f13-equipamento.png', full_page=True)
    cel.locator('[data-salvar-equipamento]').click()
    cel.locator('[data-inspecionar]').wait_for(timeout=10000)


def inspecao(cel):
    """[F13-R02] a inspeção pelas perguntas do pronto, com a assinatura obrigatória; [F13-R01] o PDF do celular."""
    cel.locator('[data-inspecionar]').click()
    insp = cel.locator('[data-fazer-inspecao]')
    insp.wait_for(timeout=10000)
    itens = insp.locator('[data-item]')
    n = len(next(p for p in PRONTOS if p['chave'] == 'elevador_cremalheira')['dados']['itens'])
    conferir(itens.count() == n, f'[F13-R02] a inspeção devia ter as {n} perguntas do pronto: {itens.count()}')
    for k in range(itens.count()):
        itens.nth(k).locator('[data-responder="nao_se_aplica"]').last.click()
    conferir(insp.locator('[data-concluir]').is_disabled(), '[F13-R02] o "Concluir" devia esperar a assinatura do RT')
    assinar(cel, 'Responsável técnico', 'Eng. Fulano de Tal')
    insp.locator('[data-concluir]').click()
    cel.locator('[data-aviso-sem-computador]').wait_for(timeout=10000)
    conferir(cel.locator('[data-na-fila]').count() == 1, '[F13-R01] a inspeção devia estar em "Para enviar"')
    conferir(cel.locator('[data-mudanca-na-fila]').count() == 4, '[F13-R01] o cliente, a obra, o equipamento e a ida na fila')
    cel.locator('[data-relatorio]').first.click()
    cel.wait_for_timeout(1500)
    r = ((cel.evaluate('() => window.__campo') or {}).get('pdfs') or [{}])[0]
    conferir(r.get('empresa') == 'Inspeções Exemplo da Fase 13', f'[F13-R01] o relatório sem a empresa: {r.get("empresa")}')
    conferir('Eng. Fulano de Tal' in json.dumps(r, ensure_ascii=False) and 'MG-000000/D' in json.dumps(r, ensure_ascii=False),
             '[F13-R01] o relatório sem o RT e o CREA')
    conferir((r.get('layout') or {}).get('blocos'), '[F13-R02] o relatório do celular devia sair pelos blocos do pronto')
    cel.screenshot(path=F + 'f13-para-enviar.png', full_page=True)
    print('Inspeção sem o computador: as perguntas do pronto, a assinatura e o PDF com a empresa e o RT')


def parear(cel, chave):
    """[F13-R03] o pareamento e a sincronia sozinha."""
    cel.locator('[data-ir-parear]').click()
    cel.locator('[data-texto-qr]').fill(json.dumps({'url': 'http://127.0.0.1:8797', 'chave': chave}))
    cel.locator('[data-parear-texto]').click()
    # a sincronia sozinha: a fila esvazia e as cinco mudanças (com a inspeção) ficam "No ERP"
    cel.wait_for_function("""() => document.querySelectorAll('[data-na-fila]').length === 0 &&
        [...document.querySelectorAll('[data-mudanca-na-fila]')].filter((m) => m.textContent.includes('No ERP')).length === 5""", timeout=30000)
    enviadas = cel.locator('[data-mudanca-na-fila]')
    conferir(enviadas.count() == 5 and all('No ERP' in t for t in enviadas.all_inner_texts()),
             f'[F13-R03] o celular devia mandar tudo ao parear: {enviadas.all_inner_texts()}')
    print('Parear: o celular mandou tudo sozinho')


def no_erp(pg):
    """[F13-R03] "Aceitar tudo" cria o modelo e o tipo do pronto; a inspeção fica com o modelo do tipo."""
    lista = api(pg, 'campo_mudancas_listar', {})
    conferir(len(lista) == 5, f'[F13-R03] o ERP devia ter 5 mudanças do celular: {len(lista)}')
    tudo = api(pg, 'campo_mudancas_aceitar_tudo', {})
    conferir(not tudo['falharam'], f'[F13-R03] falharam: {tudo["falharam"]}')
    e = next((x for x in api(pg, 'equipamento_listar', {}) if x['identificacao'] == 'Elevador F13'), None)
    conferir(e is not None, '[F13-R03] o elevador não entrou no ERP')
    if not e:
        return None
    tipo = next(t for t in api(pg, 'equipamento_tipo_listar', {}) if t['id'] == e['tipo_id'])
    modelo = api(pg, 'equipamento_modelo_ver', {'id': tipo['dados']['modelo_id']})
    conferir(modelo['pronto'] == PRONTO, f'[F13-R03] o tipo devia usar o modelo do pronto: {modelo["pronto"]}')
    ins = api(pg, 'inspecao_listar', {'equipamento_id': e['id']})
    i = api(pg, 'inspecao_ver', {'id': ins[0]['id']}) if ins else {}
    conferir(i.get('modelo_id') == modelo['id'] and len(i.get('assinaturas', [])) == 1,
             f'[F13-R03] a inspeção devia ter o modelo do tipo e a assinatura: {i.get("modelo_id")}')
    pg.goto(ERP + f'#/equipamentos/{e["id"]}')
    pg.wait_for_timeout(1500)
    pg.screenshot(path=F + 'f13-erp-equipamento.png')
    print(f'ERP: o tipo "{tipo["dados"]["nome"]}" com o modelo do pronto e a inspeção com ele')
    return tipo['dados']['nome']


def depois(cel, tipo):
    """[F13-R02] depois de o ERP aceitar, o pronto do elevador some da escolha do tipo."""
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_timeout(4000)
    conferir(cel.locator('[data-mudanca-na-fila]').count() == 0, '[F13-R03] as mudanças aceitas deviam sair do celular')
    ir_equipamentos(cel)
    cel.locator('[data-novo-equipamento-abrir]').click()
    valores = [o.get_attribute('value') for o in cel.locator('[data-tipos-prontos] option').all()]
    conferir(len(valores) == len(PRONTOS) - 1 and TIPO_DO_PRONTO not in valores, f'[F13-R02] o pronto do elevador devia sumir: {valores}')
    doErp = cel.locator('[data-tipo] optgroup[label="Tipos do ERP"] option').all_inner_texts()
    conferir(tipo in doErp, f'[F13-R02] o tipo novo do ERP devia aparecer: {doErp}')
    cel.screenshot(path=F + 'f13-depois.png', full_page=True)
    print('Depois: o pronto do elevador some, o tipo do ERP aparece')


def main():
    servidor = subprocess.Popen([sys.executable, '-m', 'http.server', '8796', '-d', 'app/dist-campo'],
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        with sync_playwright() as p:
            b = p.chromium.launch()
            pg = b.new_page(viewport={'width': 1500, 'height': 950})
            pg.goto(ERP)
            ligado = api(pg, 'campo_salvar', {'ligado': True, 'porta': 8797})
            chave = re.search(r'chave=([0-9a-f]+)', ligado.get('link_ics') or '').group(1)
            ctx = b.new_context(viewport={'width': 390, 'height': 844}, is_mobile=True, has_touch=True)
            cel = ctx.new_page()
            cel.goto(CAMPO)
            ctx.set_offline(True)  # o celular novo, longe do escritório
            comecar(cel)
            equipamento_novo(cel)
            inspecao(cel)
            ctx.set_offline(False)
            pg.wait_for_timeout(1000)  # o vigia já ligou o servidor de campo
            parear(cel, chave)
            tipo = no_erp(pg)
            if tipo:
                depois(cel, tipo)
            b.close()
    finally:
        servidor.terminate()
    print('\nfase13.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
