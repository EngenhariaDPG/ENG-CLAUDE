# Ponta a ponta do mapa dos clientes no ERP 1.3 (dados fictícios em ruas públicas de Juiz de Fora e
# cidades vizinhas): os clientes aparecem no centro da cidade, "Localizar os endereços" procura no
# OpenStreetMap (internet) e o mapa redesenha; o fornecedor pelo filtro; o sem cidade fica listado.
# Sobe só o ERP (so-erp.sh). Fotos em /tmp/claude-0/e2e8/mapa-*.png.
import json, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
erros = []


def api(pg, cmd, args):
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


CLIENTES = [
    ('Condomínio Exemplo Centro', 'Rua Halfeld, 400', 'Juiz de Fora', '36010-002', False),
    ('Hospital Exemplo', 'Avenida Barão do Rio Branco, 2000', 'Juiz de Fora', None, False),
    ('Indústria Exemplo', 'Rua Coronel Vidal, 100', 'Matias Barbosa', None, False),
    ('Escola Exemplo', None, 'Santos Dumont', None, False),
    ('Laboratório Exemplo', 'Rua Santo Antônio, 500', 'Juiz de Fora', None, True),
]

with sync_playwright() as p:
    b = p.chromium.launch()
    pg = b.new_page(viewport={'width': 1366, 'height': 900})
    pg.on('pageerror', lambda e: erros.append(pg.url + ' ' + str(e)))
    pg.goto(ERP); pg.wait_for_timeout(3000)
    for nome, rua, cidade, cep, forn in CLIENTES:
        api(pg, 'parceiro_salvar', {'dados': {'nome': nome, 'cliente': not forn, 'fornecedor': forn, 'endereco': rua,
                                              'cidade': cidade, 'uf': 'MG', 'cep': cep.replace('-', '') if cep else None}})
    api(pg, 'parceiro_salvar', {'dados': {'nome': 'Sem Cidade Exemplo', 'cliente': True}})
    pg.goto(ERP + '#/mapa')
    pg.get_by_text('Localizar os endereços (4)').wait_for()
    pg.wait_for_timeout(2500)
    pg.screenshot(path=F + 'mapa-1-centro.png')
    assert pg.locator('path.leaflet-interactive').count() == 4, 'quatro clientes no centro das cidades'
    pg.get_by_text('Localizar os endereços (4)').click()
    pg.get_by_text('faltam 0').first.wait_for(timeout=60000)
    pg.wait_for_timeout(3000)
    pg.screenshot(path=F + 'mapa-2-localizados.png')
    m = api(pg, 'mapa_clientes', {'papel': 'cliente'})
    precisoes = sorted(x['precisao'] for x in m['marcadores'])
    print('precisões depois de localizar:', precisoes, '| sem endereço:', m['sem_endereco'])
    assert m['a_procurar'] == 0 and m['sem_endereco'] == ['Sem Cidade Exemplo']
    assert precisoes.count('endereco') >= 2, 'ao menos as ruas de JF achadas'
    pg.locator('path.leaflet-interactive').first.dispatch_event('click')
    pg.locator('.leaflet-popup-content').wait_for()
    pg.screenshot(path=F + 'mapa-3-balao.png')
    pg.get_by_label('Quem aparece').select_option('fornecedor')
    pg.wait_for_timeout(1500)
    assert pg.locator('path.leaflet-interactive').count() == 1
    print('erros de página:', erros)
    b.close()
    sys.exit(1 if erros else 0)
