# Ponta a ponta da fase 30 (docs/acabamento/fase-30.md): as obras do CNO como no JF Obras e a empresa da obra.
#   [F30-R01] a tela abre na aba "Todas", com as obras de todas as marcações;
#   [F30-R02] 450 obras em páginas de 200, com o total e "Próxima";
#   [F30-R03] "Ver a empresa (Raio-X)" mostra a empresa da base da Receita, os sócios e a dívida da PGFN (base
#             importada); o CNPJ fora da base avisa; "Raio-X completo" cadastra a empresa e abre a ficha no Raio-X.
# Dados fictícios, direto no banco do teste.
#   (cd app && pnpm build) && cargo build --bin eng && bash tools/ponta_a_ponta/so-crm.sh && python3 tools/ponta_a_ponta/fase30.py
import json, os, subprocess, sys, time, urllib.request
from playwright.sync_api import sync_playwright

CRM = 'http://127.0.0.1:8788/'
erros = []


def conferir(cond, msg):
    """Anota a falha e segue (o resumo no fim diz se passou)."""
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def sql(comandos, valor=False):
    """Roda os comandos no banco do Eng CRM de teste (com `valor`, devolve a saída)."""
    r = subprocess.run(['psql', '-h', '127.0.0.1', '-U', 'postgres', '-d', 'eng_crm_e2e8', '-Atqc',
                        'SET search_path = crm, base, public; ' + ' '.join(comandos)], check=True,
                       env={**os.environ, 'PGPASSWORD': 'eng'}, capture_output=True, text=True)
    return r.stdout.strip()


def api(comando, dados):
    """Chama um comando do servidor de teste."""
    req = urllib.request.Request(CRM + 'api/' + comando, data=json.dumps(dados).encode(),
                                 headers={'content-type': 'application/json'})
    return json.load(urllib.request.urlopen(req, timeout=60))


def dados_de_teste():
    """450 obras em Juiz de Fora (3 com interesse, 2 descartadas); a obra 6 é da filial da construtora (só a matriz
    está na base, com dois sócios e a dívida da PGFN) e a 7 é de um CNPJ fora da base."""
    sql([
        "INSERT INTO receita_importacao (uf, mes, estabelecimentos) VALUES ('MG', '2026-11', 1);",
        "INSERT INTO receita_empresa (cnpj_basico, razao_social, natureza_juridica, capital_social, porte) "
        "VALUES (11222333, 'CONSTRUTORA EXEMPLO LTDA', 2062, 250000, '03');",
        "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, matriz, nome_fantasia, data_inicio, cnae_principal, uf, "
        "municipio, telefone1) VALUES ('11222333000181', 11222333, true, 'EXEMPLO OBRAS', DATE '2010-05-03', 4120400, 'MG', "
        "4733, '3232150000');",
        "INSERT INTO receita_socio (cnpj_basico, nome, tipo, qualificacao) VALUES (11222333, 'MARIA EXEMPLO', 2, 49), "
        "(11222333, 'JOAO EXEMPLO', 2, 22);",
        "INSERT INTO pgfn_divida (cnpj, sistema, inscricoes, valor, ajuizadas) VALUES ('11222333000181', 'fgts', 2, 85000, 1);",
        "INSERT INTO base_publica (fonte, referencia, registros) VALUES ('pgfn', 'teste', 1);",
        "INSERT INTO obra_cno (cno, nome, situacao, inicio, municipio, uf, marcacao) "
        "SELECT '1' || lpad(n::text, 11, '0'), 'Obra ' || n, 'ativa', DATE '2026-12-01' - n, 'Juiz de Fora', 'MG', "
        "CASE WHEN n <= 3 THEN 'interesse' WHEN n <= 5 THEN 'descartada' ELSE 'nova' END FROM generate_series(1, 450) n;",
        "UPDATE obra_cno SET cnpj_responsavel = '11222333000262', nome_empresarial = 'CONSTRUTORA EXEMPLO LTDA', "
        "qualificacao = '53' WHERE cno = '100000000006';",
        "UPDATE obra_cno SET cnpj_responsavel = '99888777000166', nome_empresarial = 'OUTRA EXEMPLO LTDA' WHERE cno = '100000000007';",
    ])


def todas_e_paginas(pg):
    pg.goto(CRM + '#/obras-cno')
    pg.locator('tr[data-cno]').first.wait_for()
    aba = pg.get_by_role('tab', name='Todas')
    conferir(aba.get_attribute('aria-selected') == 'true', '[F30-R01] a tela não abre na aba "Todas"')
    conferir(pg.locator('tr[data-cno]').count() == 200, f'[F30-R02] a página 1 não tem 200 obras ({pg.locator("tr[data-cno]").count()})')
    pag = pg.locator('[data-paginas]').inner_text()
    conferir('Página 1 de 3' in pag and '450 obras' in pag, f'[F30-R02] a paginação: {pag!r}')
    conferir(pg.locator('tr[data-cno="100000000001"]').count() == 1, '[F30-R01] a obra com interesse não aparece em "Todas"')
    pg.locator('[data-proxima]').click()
    pg.wait_for_timeout(800)
    pg.locator('[data-proxima]').click()
    pg.wait_for_timeout(800)
    conferir(pg.locator('tr[data-cno]').count() == 50, f'[F30-R02] a página 3 não tem 50 obras ({pg.locator("tr[data-cno]").count()})')
    pg.screenshot(path='/tmp/claude-0/f30-paginas.png', full_page=True)
    pg.get_by_role('tab', name='Novas').click()
    pg.wait_for_timeout(800)
    pag = pg.locator('[data-paginas]').inner_text()
    conferir('Página 1 de 3' in pag and '445 obras' in pag, f'[F30-R02] a aba Novas volta para a página 1: {pag!r}')


def empresa_da_obra(pg):
    pg.goto(CRM + '#/obras-cno')
    pg.locator('tr[data-cno]').first.wait_for()
    # a obra 7: CNPJ fora da base
    pg.locator('tr[data-cno="100000000007"] [data-ver-empresa]').click()
    pg.locator('[data-fora-da-base]').wait_for(timeout=15000)
    conferir('99.888.777/0001-66' in pg.locator('[data-fora-da-base]').inner_text(), '[F30-R03] o aviso do CNPJ fora da base')
    pg.keyboard.press('Escape')
    pg.wait_for_timeout(500)
    # a obra 6: a filial; a matriz está na base
    pg.locator('tr[data-cno="100000000006"] [data-ver-empresa]').click()
    m = pg.locator('[data-empresa-da-obra]')
    m.get_by_text('Maria Exemplo').first.wait_for(timeout=15000)
    texto = m.inner_text()
    for esperado in ['Construtora Exemplo Ltda', 'Maria Exemplo', '11.222.333/0001-81', 'PGFN']:
        conferir(esperado in texto, f'[F30-R03] a empresa da obra não mostra "{esperado}"')
    pg.screenshot(path='/tmp/claude-0/f30-empresa-da-obra.png', full_page=True)
    pg.locator('[data-raio-x-completo]').click()
    pg.wait_for_url('**/#/empresas/*', timeout=10000)
    pg.wait_for_timeout(1200)
    conferir('aba=raiox' in pg.url, f'[F30-R03] a ficha não abriu no Raio-X: {pg.url}')
    conferir(pg.get_by_role('tab', name='Raio-X').get_attribute('aria-selected') == 'true', '[F30-R03] a aba Raio-X da ficha')
    n = sql(["SELECT count(*) FROM empresa WHERE cnpj = '11222333000262';"], True)
    conferir(n == '1', f'[F30-R03] a empresa cadastrada uma vez: {n}')
    pg.screenshot(path='/tmp/claude-0/f30-ficha-raio-x.png', full_page=True)


with sync_playwright() as p:
    dados_de_teste()
    nav = p.chromium.launch()
    pg = nav.new_page(viewport={'width': 1400, 'height': 900})
    pg.on('pageerror', lambda e: erros.append(f'erro na página: {e}'))
    for passo in [todas_e_paginas, empresa_da_obra]:
        print('-', passo.__name__)
        try:
            passo(pg)
        except Exception as e:  # um passo que quebra não esconde os outros
            erros.append(f'{passo.__name__}: {e}')
            print('  QUEBROU:', e)
            pg.screenshot(path='/tmp/claude-0/f30-erro.png', full_page=True)
    nav.close()

for e in erros:
    print('  -', e)
print('\nfase 30:', 'PASSOU' if not erros else f'{len(erros)} falha(s)')
sys.exit(1 if erros else 0)
