# Ponta a ponta da fase 15 do acabamento (docs/acabamento/fase-15.md): o Eng Campo mais independente.
#   [F15-R01] o celular pareado abre na tela de ícones; o voltar do navegador (o do Android) volta uma tela.
#   [F15-R02] Clientes: a correção do cliente do ERP (o contato) e o cliente novo com o CNPJ.
#   [F15-R03] Obras: a obra nova com "Usar a minha localização" (o GPS e o endereço pela internet simulados) e o mapa.
#   [F15-R04] Equipamentos: "Corrigir" no alto troca a identificação e o dono (o cliente novo).
#   [F15-R05] Inspeções: a inspeção do ERP aberta e corrigida no celular; no ERP, "Aceitar tudo" grava a correção e o
#             PDF ganha a revisão 2.
#
# Como rodar (o ERP zerado):
#   (cd app && pnpm build:erp && pnpm build:campo) && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase15.py
# Dados fictícios. As capturas ficam em /tmp/claude-0/e2e8/f15-*.png.
import datetime, json, re, subprocess, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
CAMPO = 'http://127.0.0.1:8796/campo.html'
F = '/tmp/claude-0/e2e8/'
UUID = '8f0d4c4e-0000-4000-8000-000000000151'
PONTO = {'latitude': -21.7642, 'longitude': -43.3496}
ENDERECO = {'address': {'road': 'Rua Exemplo', 'house_number': '100', 'suburb': 'Centro', 'city': 'Juiz de Fora',
                        'ISO3166-2-lvl4': 'BR-MG'}}
erros = []


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def api(pg, cmd, args=None):
    """Chama um comando do ERP aberto na página (o mesmo caminho da tela)."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args or {}])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def preparar(pg):
    """O cliente, o elevador numa obra desde ontem e a inspeção com a pergunta "a" não conforme. Devolve (cliente, eq)."""
    t = api(pg, 'equipamento_tipo_salvar', {'dados': {'nome': 'Elevador da fase 15', 'campos': [],
            'checklist': [{'id': 'a', 'texto': 'Cabo de aço'}, {'id': 'b', 'texto': 'Freio'}],
            'periodicidade': {'numero': 1, 'unidade': 'meses'}}})
    c = api(pg, 'parceiro_salvar', {'dados': {'nome': 'Locadora Exemplo da Fase 15', 'cliente': True}})
    e = api(pg, 'equipamento_salvar', {'dados': {'parceiro_id': c['id'], 'tipo_id': t['id'], 'identificacao': 'Elevador 15'}})
    o = api(pg, 'obra_salvar', {'dados': {'nome': 'Residencial Exemplo da Fase 15'}})
    eid = e['resumo']['id']
    ontem = (datetime.date.today() - datetime.timedelta(days=1)).isoformat()
    api(pg, 'equipamento_levar', {'id': eid, 'ida': {'obra_id': o['resumo']['id'], 'liberacao_inicial': ontem}})
    api(pg, 'inspecao_registrar', {'dados': {'uuid': UUID, 'equipamento_id': eid, 'data': datetime.date.today().isoformat(),
        'pendencias': [], 'itens': [{'id': 'a', 'texto': 'Cabo de aço', 'resposta': 'nao_conforme'},
                                    {'id': 'b', 'texto': 'Freio', 'resposta': 'conforme'}]}})
    return c['id'], eid


def inicio(cel, chave):
    """[F15-R01] parear, a tela de ícones e o voltar."""
    cel.goto(CAMPO)
    cel.locator('[data-texto-qr]').fill(json.dumps({'url': 'http://127.0.0.1:8797', 'chave': chave}))
    cel.locator('[data-parear-texto]').click()
    cel.locator('[data-inicio]').wait_for(timeout=20000)
    icones = [i.get_attribute('data-icone') for i in cel.locator('[data-icone]').all()]
    # desde a fase 16 (F16-R03), também o ícone Modelos
    conferir(icones == ['equipamentos', 'clientes', 'obras', 'inspecoes', 'modelos', 'fila', 'ajustes'], f'[F15-R01] os ícones: {icones}')
    cel.screenshot(path=F + 'f15-inicio.png')
    cel.locator('[data-icone="ajustes"]').click()
    cel.locator('[data-ajustes]').wait_for()
    cel.go_back()
    cel.locator('[data-inicio]').wait_for(timeout=5000)
    conferir(cel.locator('[data-voltar]').count() == 0, '[F15-R01] a tela inicial não tem o voltar')
    print('Início: os sete ícones e o voltar')


def clientes(cel, cliente):
    """[F15-R02] a correção do cliente do ERP e o cliente novo."""
    cel.locator('[data-icone="clientes"]').click()
    cel.locator(f'[data-cliente-item="{cliente}"]').click()
    cel.locator('[data-corrigir-cliente]').click()
    for campo, valor in [('telefone', '(32) 3333-0000'), ('email', 'contato@exemplo.com.br'), ('cidade', 'Juiz de Fora'), ('uf', 'mg')]:
        cel.locator(f'[data-cliente-campo="{campo}"]').fill(valor)
    cel.locator('[data-salvar-cliente]').click()
    cel.locator(f'[data-ficha-cliente="{cliente}"]').wait_for()
    conferir('3333-0000' in cel.locator(f'[data-ficha-cliente="{cliente}"]').inner_text(), '[F15-R02] a ficha não mostra a correção')
    cel.go_back()
    cel.locator('[data-novo-cliente]').click()
    cel.locator('[data-cliente-nome]').fill('Locadora Nova da Fase 15')
    cel.locator('[data-cliente-campo="cnpj"]').fill('11.222.333/0001-81')
    cel.screenshot(path=F + 'f15-cliente-novo.png')
    cel.locator('[data-salvar-cliente]').click()
    ficha = cel.locator('[data-ficha-cliente]')
    ficha.wait_for()
    conferir(ficha.locator('[data-cliente-cnpj]').inner_text() == '11.222.333/0001-81', '[F15-R02] o CNPJ do cliente novo')
    cel.locator('[data-ir-inicio]').click()
    print('Clientes: a correção e o cliente novo')


def obras(cel):
    """[F15-R03] a obra nova com o GPS e o endereço do ponto."""
    cel.locator('[data-icone="obras"]').click()
    cel.locator('[data-nova-obra-abrir]').click()
    cel.locator('[data-obra-nome]').fill('Obra do GPS da Fase 15')
    cel.locator('[data-usar-gps]').click()
    cel.locator('[data-gps-situacao="ok"]').wait_for(timeout=15000)
    conferir(cel.locator('[data-obra="endereco"]').input_value() == 'Rua Exemplo, 100 – Centro'
             and cel.locator('[data-obra="uf"]').input_value() == 'MG', '[F15-R03] o endereço do GPS não foi preenchido')
    cel.screenshot(path=F + 'f15-obra-gps.png', full_page=True)
    cel.locator('[data-salvar-obra]').click()
    cel.locator('[data-ficha-obra]').wait_for()
    conferir(cel.locator('[data-abrir-mapa]').count() == 1, '[F15-R03] a ficha da obra sem "Abrir no mapa"')
    cel.locator('[data-ir-inicio]').click()
    print('Obras: a obra nova com o ponto do GPS e o endereço')


def equipamento(cel, eid):
    """[F15-R04] "Corrigir" no alto: a identificação e o dono (o cliente novo)."""
    cel.locator('[data-icone="equipamentos"]').click()
    cel.locator(f'[data-equipamento="{eid}"]').click()
    cel.locator('[data-abrir-corrigir]').click()
    dono = cel.locator('[data-corrigir="cliente"]')
    dono.select_option(label='Locadora Nova da Fase 15 (novo)')
    cel.locator('[data-corrigir="identificacao"]').fill('Elevador 15-A')
    cel.screenshot(path=F + 'f15-equipamento.png', full_page=True)
    cel.locator('[data-salvar-correcao]').click()
    cel.wait_for_timeout(500)
    conferir('Locadora Nova da Fase 15' in cel.locator('[data-ficha-equipamento]').inner_text(), '[F15-R04] o dono novo não aparece na ficha')
    cel.locator('[data-ir-inicio]').click()
    print('Equipamento: a identificação e o dono corrigidos')


def inspecao(cel):
    """[F15-R05] a inspeção do ERP corrigida no celular."""
    cel.locator('[data-icone="inspecoes"]').click()
    item = cel.locator(f'[data-inspecao-item="{UUID}"]')
    conferir('INS-' in item.inner_text(), '[F15-R05] a inspeção do ERP sem o número')
    item.click()
    cel.locator('[data-corrigir-inspecao]').click()
    insp = cel.locator('[data-fazer-inspecao]')
    insp.wait_for()
    conferir(insp.locator('[data-modo-correcao]').count() == 1, '[F15-R05] a tela não diz que é a correção')
    insp.locator('[data-item="1"] [data-responder="conforme"]').click()
    insp.locator('textarea[placeholder^="Observações gerais"]').fill('Corrigido no celular')
    cel.screenshot(path=F + 'f15-correcao.png', full_page=True)
    insp.locator('[data-concluir]').click()
    cel.locator(f'[data-ver-inspecao="{UUID}"]').wait_for()
    conferir('correção a enviar' in cel.locator(f'[data-ver-inspecao="{UUID}"]').inner_text(), '[F15-R05] a correção não ficou a enviar')
    print('Inspeção: a do ERP corrigida no celular')


def no_erp(pg, cel, cliente, eid):
    """A sincronia e o "Aceitar tudo": o que o celular corrigiu entra no ERP."""
    cel.locator('[data-ir-fila]').click()
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_function("() => [...document.querySelectorAll('[data-mudanca-na-fila]')].every((m) => m.textContent.includes('No ERP'))", timeout=30000)
    tudo = api(pg, 'campo_mudancas_aceitar_tudo', {})
    conferir(not tudo['falharam'], f'falharam: {tudo["falharam"]}')
    c = api(pg, 'parceiro_ver', {'id': cliente})
    conferir(c['dados']['telefone'] == '(32) 3333-0000' and c['dados']['uf'] == 'MG', f'[F15-R02] o cliente no ERP: {c["dados"]}')
    e = api(pg, 'equipamento_ver', {'id': eid})
    dono = api(pg, 'parceiro_ver', {'id': e['dados']['parceiro_id']})
    conferir(e['dados']['identificacao'] == 'Elevador 15-A' and dono['dados']['documento'] == '11222333000181',
             f'[F15-R04] o equipamento no ERP: {e["dados"]["identificacao"]}, {dono["dados"]["nome"]}')
    o = api(pg, 'obra_listar', {'busca': 'Obra do GPS'})
    ver = api(pg, 'obra_ver', {'id': o[0]['id']}) if o else {}
    conferir(ver.get('resumo', {}).get('dados', {}).get('latitude') == PONTO['latitude'], '[F15-R03] a obra no ERP sem o ponto')
    ins = [i for i in api(pg, 'inspecao_listar', {'equipamento_id': eid})]
    i = api(pg, 'inspecao_ver', {'id': ins[0]['id']})
    doc = api(pg, 'documento_ver', {'id': i['resumo']['documento_id']})
    conferir(i['observacoes'] == 'Corrigido no celular' and len(doc['revisoes']) == 2,
             f'[F15-R05] a inspeção corrigida no ERP: {i["observacoes"]}, {len(doc["revisoes"])} revisões')
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_timeout(4000)
    conferir(cel.locator('[data-mudanca-na-fila]').count() == 0, 'as mudanças aceitas deviam sair do celular')
    print('ERP: o cliente, a obra com o ponto, o dono do equipamento e a inspeção corrigida (revisão 2)')


def main():
    servidor = subprocess.Popen([sys.executable, '-m', 'http.server', '8796', '-d', 'app/dist-campo'],
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        with sync_playwright() as p:
            b = p.chromium.launch()
            pg = b.new_page(viewport={'width': 1500, 'height': 950})
            pg.goto(ERP)
            cliente, eid = preparar(pg)
            ligado = api(pg, 'campo_salvar', {'ligado': True, 'porta': 8797})
            chave = re.search(r'chave=([0-9a-f]+)', ligado.get('link_ics') or '').group(1)
            pg.wait_for_timeout(6000)  # o vigia liga o servidor de campo
            ctx = b.new_context(viewport={'width': 390, 'height': 844}, device_scale_factor=2, is_mobile=True, has_touch=True,
                                geolocation=PONTO, permissions=['geolocation'])
            ctx.route('https://nominatim.openstreetmap.org/**', lambda r: r.fulfill(json=ENDERECO))
            cel = ctx.new_page()
            inicio(cel, chave)
            clientes(cel, cliente)
            obras(cel)
            equipamento(cel, eid)
            inspecao(cel)
            no_erp(pg, cel, cliente, eid)
            b.close()
    finally:
        servidor.terminate()
    print('\nfase15.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
