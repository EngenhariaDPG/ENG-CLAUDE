# Ponta a ponta da fase 22 (docs/acabamento/fase-22.md): o lugar da obra na ficha do ERP. Usa a internet de
# verdade (Esri, IBGE, OpenTopoData); o ponto é o centro de uma cidade, não uma obra; os dados são fictícios.
#   [F22-R01] o ponto da obra no satélite e no mapa; "Acertar o ponto" com um clique; os links para o Google;
#   [F22-R02] "Atualizar dados" traz a data da foto no ponto;
#   [F22-R03] Configurações > Mapas e satélite: o Esri testado sem chave; o Mapbox sem chave não fica padrão;
#   [F22-R04] as fotos antigas, uma por data, com a miniatura; uma delas vai para o mapa com a data dela;
#   [F22-R05] o município do IBGE com a população e a altitude;
#   [F22-R06] o Raio-X por regras com as evidências numeradas; com a IA desligada, o aviso.
#
# Como rodar (o ERP zerado, com o front novo):
#   (cd app && pnpm build:erp) && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase22.py
import json, subprocess, sys, time, os
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
OUT = '/tmp/claude-0/fase22-'
PONTO = (-21.7613, -43.35)  # o centro de Juiz de Fora (um lugar público)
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


def pedacos(pg, trecho):
    """Quantas imagens do mapa vieram do endereço com o trecho e já carregaram."""
    return pg.evaluate("""(t) => [...document.querySelectorAll('[data-mapa-da-obra] .leaflet-tile-pane img')]
        .filter((i) => i.src.includes(t) && i.complete && i.naturalWidth > 0).length""", trecho)


def ficha(pg, obra):
    pg.goto(ERP + f'#/obras/{obra}')
    pg.locator('[data-lugar-da-obra]').wait_for(timeout=20000)
    pg.wait_for_timeout(2500)
    # [F22-R01] o satélite do Esri com o ponto; o mapa de ruas no botão
    conferir(pedacos(pg, 'arcgisonline.com') >= 4, '[F22-R01] o satélite do Esri não carregou')
    conferir(pg.locator('[data-mapa-da-obra] path.leaflet-interactive').count() >= 2, '[F22-R01] o ponto da obra não aparece')
    conferir('Atualizar dados' in pg.locator('[data-data-da-foto]').inner_text(), '[F22-R02] a data antes de consultar')
    pg.locator('[data-modo="mapa"]').click(); pg.wait_for_timeout(2000)
    conferir(pedacos(pg, 'openstreetmap.org') >= 4, '[F22-R01] o mapa de ruas não carregou')
    pg.locator('[data-modo="satelite"]').click(); pg.wait_for_timeout(500)
    links = pg.locator('[data-lugar-da-obra] button.link').all_inner_texts()
    conferir(links == ['Google Maps', 'Street View', 'Google Earth'], f'[F22-R01] links {links}')


def atualizar(pg):
    # [F22-R02] e [F22-R05]: a data da foto e os dados públicos (a internet de verdade)
    pg.locator('[data-atualizar-lugar]').click()
    pg.locator('[data-dados-publicos] dl').wait_for(timeout=90000)
    pg.wait_for_timeout(500)
    data = pg.locator('[data-data-da-foto]').inner_text()
    conferir('Foto de ' in data and 'cm por pixel' in data and 'Esri' in data, f'[F22-R02] a data da foto: {data}')
    pub = pg.locator('[data-dados-publicos]').inner_text()
    conferir('Juiz de Fora' in pub and 'habitantes' in pub, f'[F22-R05] o IBGE: {pub}')
    conferir('m (SRTM 30 m)' in pub, f'[F22-R05] a altitude: {pub}')
    print('  ', data)


def antigas(pg):
    # [F22-R04] as fotos antigas: uma por data, a miniatura carregada, uma delas no mapa
    pg.locator('[data-buscar-antigas]').click()
    pg.locator('[data-foto-antiga]').first.wait_for(timeout=150000)
    n = pg.locator('[data-foto-antiga]').count()
    datas = [pg.locator('[data-foto-antiga]').nth(i).get_attribute('data-foto-antiga') for i in range(n)]
    conferir(n >= 2 and len(set(datas)) == n, f'[F22-R04] fotos antigas: {datas}')
    conferir(datas == sorted(datas, reverse=True), f'[F22-R04] da mais nova para a mais velha: {datas}')
    pg.wait_for_timeout(2000)
    ok = pg.evaluate("() => [...document.querySelectorAll('[data-foto-antiga] img')].filter((i) => i.complete && i.naturalWidth > 0).length")
    conferir(ok >= 2, f'[F22-R04] miniaturas carregadas: {ok}')
    pg.locator('[data-foto-antiga]').last.click(); pg.wait_for_timeout(2500)
    data = pg.locator('[data-data-da-foto]').inner_text()
    conferir(data.startswith('Foto antiga') and 'Wayback' in data, f'[F22-R04] a data da foto antiga: {data}')
    conferir(pedacos(pg, 'wayback.maptiles') >= 4, '[F22-R04] a foto antiga não foi para o mapa')
    pg.screenshot(path=f'{OUT}antiga.png', full_page=False)
    pg.locator('[data-foto-antiga]').last.click(); pg.wait_for_timeout(800)
    print('  ', n, 'fotos antigas:', ', '.join(datas))


def ponto(pg, obra):
    # [F22-R01] "Acertar o ponto": um clique no mapa grava o ponto novo
    antes = api(pg, 'obra_ver', {'id': obra})['resumo']['dados']
    pg.locator('[data-marcar]').click()
    caixa = pg.locator('[data-mapa-da-obra]').bounding_box()
    pg.mouse.click(caixa['x'] + caixa['width'] / 2 + 60, caixa['y'] + caixa['height'] / 2 + 40)
    pg.wait_for_timeout(1500)
    depois = api(pg, 'obra_ver', {'id': obra})['resumo']['dados']
    conferir(depois['latitude'] < antes['latitude'] and depois['longitude'] > antes['longitude'], f'[F22-R01] o ponto novo: {depois}')
    # o formulário ficou com o ponto novo: gravar a ficha não volta o ponto antigo
    pg.locator('input').first.fill('Obra Exemplo da Fase 22 (editada)')
    pg.get_by_role('button', name='Gravar a obra').click(); pg.wait_for_timeout(1000)
    gravado = api(pg, 'obra_ver', {'id': obra})['resumo']['dados']
    conferir(gravado['latitude'] == depois['latitude'], f'[F22-R01] gravar a ficha voltou o ponto: {gravado}')


def raio_x(pg):
    # [F22-R06] o Raio-X por regras, com as evidências; com a IA desligada, o aviso
    pg.locator('[data-raio-x-regras]').click()
    pg.locator('[data-evidencia]').first.wait_for(timeout=20000)
    ev = pg.locator('[data-evidencia]').count()
    texto = pg.locator('[data-raio-x-obra]').inner_text()
    conferir(ev >= 6 and 'por regras' in texto, f'[F22-R06] {ev} evidências')
    conferir('Qual é o número do CNO' in texto, '[F22-R06] a pergunta do CNO')
    pg.locator('[data-raio-x-ia]').click()
    pg.locator('[data-aviso-raio-x]').wait_for(timeout=60000)
    pg.locator('[data-raio-x-obra]').screenshot(path=f'{OUT}raio-x.png')


def configuracoes(pg):
    # [F22-R03] o Esri testado sem chave; o Mapbox sem chave não dá para ser o padrão
    pg.goto(ERP + '#/config?secao=mapas')
    pg.locator('[data-config-mapas]').wait_for(timeout=20000)
    conferir(pg.locator('[data-fornecedor-config]').count() == 3, '[F22-R03] três fornecedores')
    pg.locator('[data-fornecedor-config="esri"] button', has_text='Testar').click()
    pg.locator('[data-teste="esri"]').wait_for(timeout=30000)
    conferir('funcionando' in pg.locator('[data-teste="esri"]').inner_text(), '[F22-R03] o teste do Esri')
    conferir(pg.locator('[data-fornecedor-config="mapbox"] input[type=radio]').is_disabled(), '[F22-R03] o Mapbox sem chave como padrão')
    pg.screenshot(path=f'{OUT}config.png', full_page=True)


def com_a_csp(b, obra):
    """[F22-R01] e [F22-R04] pela CSP do instalador: o satélite atual e a miniatura antiga carregam, sem recusa."""
    # o ponto volta ao do começo (o passo do clique mudou), para as fotos antigas guardadas valerem de novo
    pg0 = b.contexts[0].pages[0]
    api(pg0, 'obra_lugar_ponto', {'obra_id': obra, 'lat': PONTO[0], 'lon': PONTO[1]})
    proxy = subprocess.Popen([sys.executable, os.path.join(os.path.dirname(__file__), 'servir_csp_erp.py')], stderr=subprocess.DEVNULL)
    try:
        time.sleep(1.5)
        pg = b.new_page(viewport={'width': 1366, 'height': 900})
        # as recusas da CSP; a da etiqueta de estilo do index.html (a tela de abertura) não conta: no programa de
        # verdade o Tauri põe o nonce nela na hora de montar
        pg.add_init_script("""window.__recusas = []; document.addEventListener('securitypolicyviolation', (e) => {
            if (!(e.target && e.target.tagName === 'STYLE' && e.target.textContent.includes('#abertura')))
                window.__recusas.push(e.violatedDirective + ' ' + (e.sample || '') + ' ' + ((e.target && e.target.outerHTML) || '').slice(0, 120)); });""")
        pg.goto(f'http://127.0.0.1:8796/#/obras/{obra}')
        pg.locator('[data-lugar-da-obra]').wait_for(timeout=20000)
        pg.wait_for_timeout(3500)
        conferir(pedacos(pg, 'arcgisonline.com') >= 4, '[F22-R01] com a CSP do instalador, o satélite não carregou')
        ok = pg.evaluate("() => [...document.querySelectorAll('[data-foto-antiga] img')].filter((i) => i.complete && i.naturalWidth > 0).length")
        conferir(ok >= 2, f'[F22-R04] com a CSP, miniaturas carregadas: {ok}')
        recusas = pg.evaluate('() => window.__recusas')
        conferir(not recusas, f'CSP recusou: {recusas[:3]}')
        pg.close()
    finally:
        proxy.terminate()


def main():
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page(viewport={'width': 1366, 'height': 900})
        pg.goto(ERP + '#/'); pg.wait_for_timeout(1500)
        o = api(pg, 'obra_salvar', {'dados': {'nome': 'Obra Exemplo da Fase 22', 'construtora': 'Construtora Exemplo',
            'cidade': 'Juiz de Fora', 'uf': 'MG', 'latitude': PONTO[0], 'longitude': PONTO[1]}})
        obra = o['resumo']['id']
        print('ficha'); ficha(pg, obra)
        print('atualizar'); atualizar(pg)
        pg.screenshot(path=f'{OUT}ficha.png', full_page=True)
        print('antigas'); antigas(pg)
        print('raio-x'); raio_x(pg)
        print('ponto'); ponto(pg, obra)
        print('configurações'); configuracoes(pg)
        print('CSP do instalador'); com_a_csp(b, obra)
        b.close()
    print('\nfase22.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
