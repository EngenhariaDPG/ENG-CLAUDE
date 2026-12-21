# Ponta a ponta da fase 31 do acabamento (docs/acabamento/fase-31.md): a aba Vistorias do ERP e o relatório do
# período.
#   [F31-R01] a aba Vistorias de Equipamentos abre no mês atual, por cliente, com os totais; troca para "Por obra" e
#             "Por mês"; o filtro de cliente e a busca; a linha abre a vistoria;
#   [F31-R02] "Relatório do período": só o resumo e com os completos; o PDF aparece na janela com o "Baixar".
#
# Como rodar (o ERP zerado):
#   (cd app && pnpm build:erp) && cargo build --bin eng-erp && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase31.py
# Dados fictícios. As capturas ficam em /tmp/claude-0/e2e8/f31-*.png.
import base64, datetime, json, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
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


def dia(antes):
    """Hoje menos `antes` dias, sem sair do mês atual (a aba abre no mês)."""
    hoje = datetime.date.today()
    return max(hoje - datetime.timedelta(days=antes), hoje.replace(day=1)).isoformat()


def preparar(pg):
    """Dois clientes, duas obras, três equipamentos e quatro vistorias no mês (uma com dois itens não conformes)."""
    tipos = api(pg, 'equipamento_tipo_listar')
    ids = {}
    for cliente, obra, nome in [('Ágape Locações Exemplo', 'Obra Norte Exemplo', 'Elevador 1'),
                                ('Ágape Locações Exemplo', 'Obra Sul Exemplo', 'Elevador 2'),
                                ('Zeta Locações Exemplo', 'Obra Norte Exemplo', 'Balancim 3')]:
        if cliente not in ids:
            ids[cliente] = api(pg, 'parceiro_salvar', {'dados': {'nome': cliente, 'cliente': True}})['id']
        if obra not in ids:
            ids[obra] = api(pg, 'obra_salvar', {'dados': {'nome': obra}})['resumo']['id']
        e = api(pg, 'equipamento_salvar', {'dados': {'parceiro_id': ids[cliente], 'tipo_id': tipos[0]['id'], 'identificacao': nome}})
        ids[nome] = e['resumo']['id']
        inicio = (datetime.date.today() - datetime.timedelta(days=90)).isoformat()
        api(pg, 'equipamento_levar', {'id': ids[nome], 'ida': {'obra_id': ids[obra], 'liberacao_inicial': inicio}})
    item = lambda i, t, r: {'id': i, 'texto': t, 'resposta': r}
    for uuid, nome, antes, nc in [('f31-1', 'Elevador 1', 6, 2), ('f31-2', 'Elevador 1', 1, 0), ('f31-3', 'Elevador 2', 3, 0), ('f31-4', 'Balancim 3', 2, 0)]:
        itens = [item('c1', 'Cremalheira lubrificada', 'nao_conforme' if nc else 'conforme'),
                 item('c2', 'Cabo de aço', 'nao_conforme' if nc > 1 else 'conforme'), item('c3', 'Placa de capacidade', 'conforme')]
        api(pg, 'inspecao_registrar', {'dados': {'uuid': uuid, 'equipamento_id': ids[nome], 'data': dia(antes), 'itens': itens}})
    return ids


def linhas(pg):
    return pg.locator('tr[data-vistoria]').count()


def aba(pg, ids):
    pg.goto(ERP + '#/equipamentos/vistorias')
    pg.locator('tr[data-vistoria]').first.wait_for(timeout=15000)
    conferir(pg.get_by_role('link', name='Vistorias', exact=True).count() >= 1, '[F31-R01] a aba Vistorias em Equipamentos')
    conferir(linhas(pg) == 4, f'[F31-R01] as quatro vistorias do mês: {linhas(pg)}')
    grupos = pg.locator('[data-titulo-grupo]').all_inner_texts()
    conferir(len(grupos) == 2 and grupos[0].startswith('Ágape Locações Exemplo'), f'[F31-R01] por cliente: {grupos}')
    totais = pg.locator('[data-totais]').inner_text()
    conferir('4' in totais and '3' in totais and '2' in totais, f'[F31-R01] os totais: {totais!r}')
    pg.screenshot(path=F + 'f31-por-cliente.png', full_page=True)
    pg.get_by_role('tab', name='Por obra').click()
    pg.wait_for_timeout(700)
    grupos = pg.locator('[data-titulo-grupo]').all_inner_texts()
    conferir([g.split(' ')[0:3] for g in grupos] == [['Obra', 'Norte', 'Exemplo'], ['Obra', 'Sul', 'Exemplo']], f'[F31-R01] por obra: {grupos}')
    pg.get_by_role('tab', name='Por mês').click()
    pg.wait_for_timeout(700)
    conferir(pg.locator('[data-titulo-grupo]').count() == 1, '[F31-R01] por mês: um grupo só no mês atual')
    pg.get_by_role('tab', name='Por cliente').click()
    pg.locator('[data-filtro-cliente]').select_option(str(ids['Zeta Locações Exemplo']))
    pg.wait_for_timeout(700)
    conferir(linhas(pg) == 1, f'[F31-R01] o filtro de cliente: {linhas(pg)}')
    pg.locator('[data-filtro-cliente]').select_option('')
    pg.wait_for_timeout(700)
    pg.locator('[data-busca]').fill('sul')
    pg.wait_for_timeout(500)
    conferir(linhas(pg) == 1, f'[F31-R01] a busca "sul": {linhas(pg)}')
    pg.locator('[data-busca]').fill('')
    pg.wait_for_timeout(500)
    pg.locator('tr[data-vistoria]').first.click()
    pg.get_by_role('dialog').first.wait_for(timeout=10000)
    conferir('Inspeção' in pg.get_by_role('dialog').first.inner_text(), '[F31-R01] a linha abre a vistoria')
    pg.keyboard.press('Escape')
    pg.wait_for_timeout(400)


def pdf_da_tela(pg):
    """O PDF que a janela mostra, lido pelo endereço blob: do iframe."""
    url = pg.locator('[data-pdf]').get_attribute('src')
    b64 = pg.evaluate("""async (u) => { const b = await (await fetch(u)).arrayBuffer();
        let s = ''; new Uint8Array(b).forEach((x) => s += String.fromCharCode(x)); return btoa(s); }""", url)
    return base64.b64decode(b64)


def relatorio(pg):
    pg.locator('[data-relatorio-periodo]').click()
    janela = pg.locator('[data-relatorio-vistorias]')
    janela.wait_for()
    conferir('4 vistorias' in janela.inner_text(), f'[F31-R02] a janela diz quantas: {janela.inner_text()[:80]!r}')
    pg.locator('[data-gerar]').click()
    pg.locator('[data-pdf]').wait_for(timeout=30000)
    resumo = pdf_da_tela(pg)
    conferir(resumo.startswith(b'%PDF'), '[F31-R02] o resumo é um PDF')
    conferir(pg.locator('[data-baixar]').get_attribute('download').startswith('vistorias-'), '[F31-R02] o Baixar com o nome')
    pg.wait_for_timeout(1500)
    pg.screenshot(path=F + 'f31-relatorio.png', full_page=True)
    pg.locator('[data-com-completos]').check()
    pg.locator('[data-gerar]').click()
    pg.wait_for_timeout(500)
    pg.locator('[data-gerar]:not([disabled])').wait_for(timeout=60000)
    completo = pdf_da_tela(pg)
    conferir(len(completo) > len(resumo), f'[F31-R02] com os completos o PDF cresce ({len(resumo)} → {len(completo)})')
    open(F + 'f31-relatorio-completo.pdf', 'wb').write(completo)
    open(F + 'f31-relatorio-resumo.pdf', 'wb').write(resumo)


with sync_playwright() as p:
    nav = p.chromium.launch()
    pg = nav.new_page(viewport={'width': 1440, 'height': 900})
    pg.on('pageerror', lambda e: erros.append(f'erro na página: {e}'))
    pg.goto(ERP)
    pg.wait_for_timeout(1500)
    ids = preparar(pg)
    for passo in [lambda pg: aba(pg, ids), relatorio]:
        try:
            passo(pg)
        except Exception as e:  # um passo que quebra não esconde os outros
            erros.append(f'passo: {e}')
            print('  QUEBROU:', e)
            pg.screenshot(path=F + 'f31-erro.png', full_page=True)
    nav.close()

for e in erros:
    print('  -', e)
print('\nfase 31:', 'PASSOU' if not erros else f'{len(erros)} falha(s)')
sys.exit(1 if erros else 0)
