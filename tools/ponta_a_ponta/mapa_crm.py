# Ponta a ponta do mapa dos clientes no Eng CRM 2.41 (dados fictícios): o cliente no mapa, "Todas as
# empresas" mostra a que não é cliente, escolher a campanha acrescenta os contatos dela (laranja) sem
# repetir o que já virou empresa. Sobe só o CRM (so-crm.sh). Fotos em /tmp/claude-0/e2e8/mapa-crm-*.png.
import json, subprocess, sys
from playwright.sync_api import sync_playwright

CRM = 'http://127.0.0.1:8788/'
F = '/tmp/claude-0/e2e8/'
erros = []


def api(pg, cmd, args):
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def sql(q):
    return subprocess.run(['psql', '-h', '127.0.0.1', '-U', 'postgres', '-d', 'eng_crm_e2e8', '-Atc', q],
                          capture_output=True, text=True, env={'PGPASSWORD': 'eng'}, check=True).stdout.strip()


def marcadores(pg):
    pg.wait_for_timeout(1500)
    return pg.locator('path.leaflet-interactive').count()


with sync_playwright() as p:
    b = p.chromium.launch()
    pg = b.new_page(viewport={'width': 1366, 'height': 900})
    pg.on('pageerror', lambda e: erros.append(pg.url + ' ' + str(e)))
    pg.goto(CRM); pg.wait_for_timeout(4000)
    c = api(pg, 'empresa_criar', {'dados': {'razao_social': 'Condomínio Exemplo', 'cidade': 'Juiz de Fora', 'uf': 'MG', 'cliente': True, 'fornecedor': False}})
    api(pg, 'empresa_criar', {'dados': {'razao_social': 'Fornecedora Exemplo', 'cidade': 'Juiz de Fora', 'uf': 'MG', 'cliente': False, 'fornecedor': True}})
    sql("INSERT INTO campanha (codigo, nome, status, filtros, canais) VALUES ('CP-0001', 'Condomínios da Zona da Mata', 'ativa', '{}', '[\"email\"]')")
    camp = sql("SELECT id FROM campanha WHERE codigo='CP-0001'")
    for cnpj, nome, cidade, emp in [('11111111000111', 'Lead Exemplo Ubá', 'Ubá', 'NULL'), ('22222222000122', 'Lead Exemplo Muriaé', 'Muriaé', 'NULL'),
                                    ('33333333000133', 'Lead Convertido', 'Juiz de Fora', str(c['id']))]:
        sql(f"INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, cidade, uf, etapa, empresa_id) VALUES ({camp}, '{cnpj}', '{nome}', '{cidade}', 'MG', 'fila', {emp})")
    pg.goto(CRM + '#/mapa')
    pg.get_by_text('Clientes (1)').wait_for()
    assert marcadores(pg) == 1
    pg.get_by_label('Todas as empresas').check()
    pg.get_by_text('Outras empresas (1)').wait_for()
    assert marcadores(pg) == 2
    pg.get_by_label('Campanha').select_option(label='Com a campanha: Condomínios da Zona da Mata')
    pg.get_by_text('Contatos da campanha (2)').wait_for()
    assert marcadores(pg) == 4, 'o lead convertido não repete'
    pg.get_by_role('button', name='Ver todos').click()
    pg.wait_for_timeout(2500)
    pg.screenshot(path=F + 'mapa-crm-1.png')
    print('CRM: 1 cliente, +1 empresa, +2 contatos da campanha; erros de página:', erros)
    b.close()
    sys.exit(1 if erros else 0)
