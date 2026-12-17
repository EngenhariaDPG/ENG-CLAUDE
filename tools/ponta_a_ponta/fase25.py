# Ponta a ponta da fase 25 (docs/acabamento/fase-25.md): a lógica do JF Obras no Eng CRM.
#   [F25-R01] Obras do CNO: o tamanho (faixas de m² e m² digitados), a pessoa (física ou jurídica) e a ordem;
#   [F25-R02] Configurações › Campanhas e busca tem as faixas de capital social; a campanha nova tem o perfil novo
#             (capital, estabelecimentos, natureza jurídica, bairro e CEP);
#   [F25-R03] a tela Base da Receita lista as empresas com os filtros, troca a ordem, exporta o CSV e cria a campanha
#             com os mesmos filtros.
# Os dados são fictícios e entram direto no banco do teste (a importação da Receita e do CNO tem os testes dela).
#   (cd app && pnpm build) && bash tools/ponta_a_ponta/so-crm.sh && python3 tools/ponta_a_ponta/fase25.py
import os, subprocess, sys
from playwright.sync_api import sync_playwright

CRM = 'http://127.0.0.1:8788/'
erros = []


def conferir(cond, msg):
    """Anota a falha e segue (o resumo no fim diz se passou)."""
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def sql(comandos):
    """Roda os comandos no banco do Eng CRM de teste."""
    subprocess.run(['psql', '-h', '127.0.0.1', '-U', 'postgres', '-d', 'eng_crm_e2e8', '-qc',
                    'SET search_path = crm, public; ' + ' '.join(comandos)], check=True,
                   env={**os.environ, 'PGPASSWORD': 'eng'})


# (raiz, razão social, natureza, capital, porte, abertura, bairro, cep, estabelecimentos) — as do teste base_fase25.rs
EMPRESAS = [
    (11222333, 'CONSTRUTORA EXEMPLO LTDA', 2062, 5_000_000, '05', '2001-05-10', 'Centro', '36010000', 3),
    (22333444, 'METALURGICA EXEMPLO SA', 2054, 800_000, '05', '2015-03-01', 'Benfica', '36090000', 1),
    (33444555, 'JOSE EXEMPLO', 2135, 10_000, '01', '2024-01-15', 'Centro', '36015000', 1),
    (44555666, 'CONDOMINIO EDIFICIO EXEMPLO', 3085, 0, '05', '1998-07-01', 'São Mateus', '36025000', 1),
    (55666777, 'COOPERATIVA EXEMPLO', 2143, 60_000, '03', '2010-09-09', 'Benfica', '36090500', 1),
]
# (cno, nome, área, CNPJ do responsável ou None para pessoa física)
OBRAS = [
    ('900000000251', 'OBRA PEQUENA', 300, '11222333000100'),
    ('900000000252', 'OBRA MEDIA', 1500, '22333444000100'),
    ('900000000253', 'CASA GRANDE', 8000, None),
]


def dados_de_teste():
    """A base da Receita de MG (cinco empresas, sete estabelecimentos) e três obras do CNO em Juiz de Fora."""
    c = ["INSERT INTO receita_importacao (uf, mes, estabelecimentos) VALUES ('MG', '2026-11', 7) ON CONFLICT DO NOTHING;",
         "INSERT INTO receita_municipio (codigo, nome) VALUES (4733, 'JUIZ DE FORA') ON CONFLICT DO NOTHING;"]
    for raiz, nome, nat, cap, porte, ab, bairro, cep, n in EMPRESAS:
        c.append(f"INSERT INTO receita_empresa (cnpj_basico, razao_social, natureza_juridica, capital_social, porte) "
                 f"VALUES ({raiz}, '{nome}', {nat}, {cap}, '{porte}');")
        for k in range(1, n + 1):
            c.append(f"INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, matriz, data_inicio, cnae_principal, bairro, "
                     f"cep, uf, municipio, telefone1) VALUES ('{raiz:08}{k:04}00', {raiz}, {str(k == 1).lower()}, '{ab}', "
                     f"4120400, '{bairro}', '{cep}', 'MG', 4733, '3232150000');")
    for cno, nome, area, cnpj in OBRAS:
        resp = f"'{cnpj}'" if cnpj else 'NULL'
        c.append(f"INSERT INTO obra_cno (cno, nome, situacao, inicio, cnpj_responsavel, municipio, uf, area, unidade) "
                 f"VALUES ('{cno}', '{nome}', 'ativa', '2026-11-01', {resp}, 'JUIZ DE FORA', 'MG', {area}, 'm2');")
    sql(c)


def linhas(pg, seletor, atributo):
    """Os valores de um atributo nas linhas da tabela, na ordem da tela."""
    pg.wait_for_timeout(900)
    return [r.get_attribute(atributo) for r in pg.locator(seletor).all()]


# ------------------------------------------------------------------ [F25-R01] Obras do CNO
def obras(pg):
    pg.goto(CRM + '#/obras-cno')
    pg.locator('[data-tamanho]').wait_for()
    todas = linhas(pg, 'tr[data-cno]', 'data-cno')
    conferir(len(todas) == 3, f'[F25-R01] as três obras na lista: {todas}')
    pg.locator('[data-pessoa]').select_option('fisica')
    conferir(linhas(pg, 'tr[data-cno]', 'data-cno') == ['900000000253'], '[F25-R01] pessoa física: só a casa')
    pg.locator('[data-pessoa]').select_option('juridica')
    conferir(sorted(linhas(pg, 'tr[data-cno]', 'data-cno')) == ['900000000251', '900000000252'],
             '[F25-R01] pessoa jurídica: as duas com CNPJ')
    pg.locator('[data-pessoa]').select_option('')
    pg.locator('[data-ordem]').select_option('maior_area')
    conferir(linhas(pg, 'tr[data-cno]', 'data-cno') == ['900000000253', '900000000252', '900000000251'],
             '[F25-R01] a ordem pela maior área')
    # as faixas padrão: a última ("Grande") pega a obra de 8.000 m²
    opcoes = pg.locator('[data-tamanho] option').all_inner_texts()
    conferir(len(opcoes) == 5, f'[F25-R01] todos, as três faixas e os m² digitados: {opcoes}')
    pg.locator('[data-tamanho]').select_option('2')
    conferir(linhas(pg, 'tr[data-cno]', 'data-cno') == ['900000000253'], '[F25-R01] a maior faixa de m²: só a casa')
    pg.locator('[data-tamanho]').select_option('livre')
    pg.locator('[data-acima-de]').fill('1000')
    pg.locator('[data-acima-de]').press('Tab')
    conferir(linhas(pg, 'tr[data-cno]', 'data-cno') == ['900000000253', '900000000252'], '[F25-R01] acima de 1.000 m²')
    pg.screenshot(path='/tmp/claude-0/f25-obras.png', full_page=True)


# ------------------------------------------------------------------ [F25-R02] faixas de capital e campanha nova
def config_e_campanha(pg):
    pg.goto(CRM + '#/config?secao=campanhas')
    sec = pg.locator('[data-faixas-capital]')
    sec.wait_for()
    conferir(sec.locator('input[aria-label^="Nome da faixa"]').count() == 3, '[F25-R02] as três faixas de capital padrão')
    pg.goto(CRM + '#/campanhas/nova')
    pg.locator('[data-perfil-empresas]').wait_for()
    conferir(pg.locator('[data-naturezas] input[type=checkbox]').count() == 8, '[F25-R02] as oito naturezas jurídicas')
    for s in ['[data-capital-max]', '[data-estab-min]', '[data-bairros]', '[data-cep]', '[data-faixa-capital]']:
        conferir(pg.locator(s).count() == 1, f'[F25-R02] o campo {s} na campanha nova')


# ------------------------------------------------------------------ [F25-R03] Base da Receita
def base(pg):
    pg.goto(CRM + '#/base-receita')
    pg.locator('[data-lista-base]').wait_for(timeout=15000)
    todas = linhas(pg, 'tr[data-cnpj]', 'data-cnpj')
    conferir(len(todas) == 7, f'[F25-R03] os sete estabelecimentos de MG: {todas}')
    conferir('7 empresa' in pg.content(), '[F25-R03] o total no resumo')
    # a ordem pelo maior capital: a construtora (5 milhões) primeiro
    pg.locator('[data-ordem-base]').select_option('capital_maior')
    conferir(linhas(pg, 'tr[data-cnpj]', 'data-cnpj')[0].startswith('11222333'), '[F25-R03] maior capital primeiro')
    # natureza jurídica: só a cooperativa
    pg.locator('[data-naturezas] label', has_text='Cooperativa').locator('input').check()
    conferir([c[:8] for c in linhas(pg, 'tr[data-cnpj]', 'data-cnpj')] == ['55666777'], '[F25-R02] natureza: a cooperativa')
    pg.locator('[data-naturezas] label', has_text='Cooperativa').locator('input').uncheck()
    # bairro e CEP
    pg.locator('[data-bairros]').fill('Benfica')
    conferir(sorted(c[:8] for c in linhas(pg, 'tr[data-cnpj]', 'data-cnpj')) == ['22333444', '55666777'], '[F25-R02] bairro Benfica')
    pg.locator('[data-cep]').fill('36090000')
    conferir([c[:8] for c in linhas(pg, 'tr[data-cnpj]', 'data-cnpj')] == ['22333444'], '[F25-R02] o CEP 36090-000')
    pg.locator('[data-cep]').fill('')
    pg.locator('[data-bairros]').fill('')
    # estabelecimentos: pelo menos 2 (a construtora, com três)
    pg.locator('[data-estab-min]').fill('2')
    conferir({c[:8] for c in linhas(pg, 'tr[data-cnpj]', 'data-cnpj')} == {'11222333'}, '[F25-R02] duas ou mais filiais')
    pg.locator('[data-estab-min]').fill('')
    # a faixa "Grande" (acima de 1 milhão) preenche o mínimo de capital
    pg.locator('[data-faixa-capital]').select_option('2')
    conferir({c[:8] for c in linhas(pg, 'tr[data-cnpj]', 'data-cnpj')} == {'11222333'}, '[F25-R02] a faixa de capital Grande')
    pg.screenshot(path='/tmp/claude-0/f25-base.png', full_page=True)
    # o CSV com a lista inteira (as três da construtora) e o aviso com o arquivo
    pg.locator('[data-exportar-base]').click()
    aviso = pg.locator('text=/exportada\\(s\\) para/')
    aviso.wait_for(timeout=10000)
    arquivo = aviso.inner_text().split(' para ', 1)[1].strip()
    conferir(os.path.isfile(arquivo), f'[F25-R03] o CSV gravado: {arquivo}')
    if os.path.isfile(arquivo):
        texto = open(arquivo, encoding='utf-8-sig').read().strip().split('\n')
        conferir(len(texto) == 4 and 'Construtora Exemplo' in texto[1] and 'Juiz de Fora' in texto[1], f'[F25-R03] o CSV tem o cabeçalho e três linhas: {texto[:2]}')
    # cria a campanha com os mesmos filtros: o capital mínimo chega preenchido
    pg.locator('[data-criar-campanha]').click()
    pg.locator('[data-perfil-empresas]').wait_for()
    conferir('/campanhas/nova' in pg.url, f'[F25-R03] abre a campanha nova: {pg.url}')
    minimo = pg.locator('[data-capital-min]').input_value()
    conferir(minimo.replace('.', '').startswith('1000000'), f'[F25-R03] o capital mínimo veio da base: {minimo!r}')


with sync_playwright() as p:
    dados_de_teste()
    nav = p.chromium.launch()
    pg = nav.new_page(viewport={'width': 1400, 'height': 900})
    pg.on('pageerror', lambda e: erros.append(f'erro na página: {e}'))
    for passo in (obras, config_e_campanha, base):
        print('-', passo.__name__)
        try:
            passo(pg)
        except Exception as e:  # um passo que quebra não esconde os outros
            erros.append(f'{passo.__name__}: {e}')
            print('  QUEBROU:', e)
            pg.screenshot(path=f'/tmp/claude-0/f25-{passo.__name__}-erro.png', full_page=True)
    nav.close()

for e in erros:
    print('  -', e)
print('\nfase 25:', 'PASSOU' if not erros else f'{len(erros)} falha(s)')
sys.exit(1 if erros else 0)
