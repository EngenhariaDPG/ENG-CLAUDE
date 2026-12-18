# Ponta a ponta da fase 27 (docs/acabamento/fase-27.md): as bases importadas nas campanhas.
#   [F27-R06] Campanha nova e Base da Receita: "Está na base" e "Não está na base", com as bases não importadas
#             desligadas; a PGFN filtra a lista;
#   [F27-R01] o Raio-X do lead mostra a dívida da PGFN e o SIF (as bases locais, sem internet);
#   [F27-R05] Configurações › Bases públicas mostra a importação que falhou; o relatório também;
#   [F27-R04] o relatório não marca atenção nos cruzamentos parciais e passa a ver o uso das bases na fila.
# Dados fictícios, direto no banco do teste.
#   (cd app && pnpm build) && cargo build --bin eng && bash tools/ponta_a_ponta/so-crm.sh && python3 tools/ponta_a_ponta/fase27.py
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
    """Três empresas de MG (a construtora na PGFN e no SIF, a metalúrgica na Semad, a padaria em nenhuma), a falha
    da importação das CAT e uma campanha com a construtora como lead. Devolve o id do lead."""
    sql([
        "INSERT INTO receita_importacao (uf, mes, estabelecimentos) VALUES ('MG', '2026-11', 3);",
        "INSERT INTO receita_empresa (cnpj_basico, razao_social, natureza_juridica, capital_social, porte) VALUES "
        "(11222333, 'CONSTRUTORA EXEMPLO LTDA', 2062, 500000, '05'), (22333444, 'METALURGICA EXEMPLO LTDA', 2062, 90000, '03'), "
        "(33444555, 'PADARIA EXEMPLO LTDA', 2062, 10000, '01');",
        "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, matriz, cnae_principal, uf, municipio, telefone1) VALUES "
        "('11222333000181', 11222333, true, 4120400, 'MG', 4733, '3232150001'), "
        "('22333444000172', 22333444, true, 2511000, 'MG', 4733, '3232150002'), "
        "('33444555000163', 33444555, true, 1091101, 'MG', 4733, '3232150003');",
        "INSERT INTO pgfn_divida (cnpj, sistema, inscricoes, valor, ajuizadas) VALUES ('11222333000181', 'fgts', 2, 85000, 1);",
        "INSERT INTO sif_estabelecimento (numero_sif, cnpj, razao_social, uf) VALUES (4321, '11222333000181', 'CONSTRUTORA EXEMPLO', 'MG');",
        "INSERT INTO semad_licenca (solicitacao, codigo_atividade, cnpj_prefixo, nome, municipio) "
        "VALUES ('S-27', 'B-05-01-0', '22333444000172', 'METALURGICA EXEMPLO', 'JUIZ DE FORA');",
        "INSERT INTO base_publica (fonte, referencia, registros) VALUES ('pgfn', 'teste', 1), ('sif', 'teste', 1), ('semad', 'teste', 1);",
        "INSERT INTO base_publica_falha (fonte, erro) VALUES ('cat', 'O portal do INSS respondeu 503');",
        "INSERT INTO campanha (codigo, nome, status, filtros, canais) VALUES ('CP-F27', 'Teste F27', 'ativa', '{}', '[]');",
        "INSERT INTO campanha_lead (campanha_id, cnpj, razao_social, etapa, cnae, cidade, uf) "
        "SELECT id, '11222333000181', 'CONSTRUTORA EXEMPLO LTDA', 'pesquisado', 4120400, 'Juiz de Fora', 'MG' FROM campanha WHERE codigo = 'CP-F27';",
    ])
    return int(sql(["SELECT l.id FROM campanha_lead l JOIN campanha c ON c.id = l.campanha_id WHERE c.codigo = 'CP-F27';"], True))


def linhas(pg):
    """Os CNPJs da tabela da Base da Receita."""
    pg.wait_for_timeout(1200)
    return sorted(r.get_attribute('data-cnpj') for r in pg.locator('tr[data-cnpj]').all())


def campanha_nova(pg):
    pg.goto(CRM + '#/campanhas/nova')
    caixa = pg.locator('[data-filtro-bases]')
    caixa.wait_for()
    pg.wait_for_timeout(800)
    conferir(caixa.locator('[data-base-tem]').count() == 9, '[F27-R06] as nove bases no "está na base"')
    conferir(caixa.locator('[data-base-fora]').count() == 9, '[F27-R06] as nove bases no "não está na base"')
    conferir(caixa.locator('[data-base-tem=pgfn]').is_enabled(), '[F27-R06] a PGFN importada fica ligada')
    conferir(not caixa.locator('[data-base-tem=ibama_ctf]').is_enabled(), '[F27-R06] o IBAMA não importado fica desligado')
    caixa.locator('[data-base-tem=pgfn]').check()
    conferir(not caixa.locator('[data-base-fora=pgfn]').is_enabled(), '[F27-R06] a mesma base não vai para os dois lados')


def base_da_receita(pg):
    pg.goto(CRM + '#/base-receita')
    pg.locator('[data-lista-base]').wait_for(timeout=15000)
    conferir(len(linhas(pg)) == 3, '[F27-R06] as três empresas sem filtro')
    pg.locator('[data-base-tem=pgfn]').check()
    conferir(linhas(pg) == ['11222333000181'], '[F27-R06] está na PGFN: só a construtora')
    pg.locator('[data-base-tem=pgfn]').uncheck()
    pg.locator('[data-base-fora=pgfn]').check()
    conferir(linhas(pg) == ['22333444000172', '33444555000163'], '[F27-R06] fora da PGFN: a metalúrgica e a padaria')
    pg.locator('[data-base-tem=semad]').check()
    conferir(linhas(pg) == ['22333444000172'], '[F27-R06] na Semad e fora da PGFN: a metalúrgica')
    pg.screenshot(path='/tmp/claude-0/f27-base.png', full_page=True)


def raio_x_do_lead(pg, lead):
    api('raio_x_lead_gerar', {'id': lead, 'ia': False})
    pg.goto(CRM + f'#/leads/{lead}')
    pg.get_by_text('dívida ativa (PGFN): ok').first.wait_for(timeout=15000)
    texto = pg.locator('body').inner_text()
    conferir('inspeção federal (SIF): ok' in texto, '[F27-R01] o SIF no Raio-X do lead')
    conferir('licença ambiental (Semad): nada' in texto, '[F27-R01] a Semad consultada, sem nada')
    pg.screenshot(path='/tmp/claude-0/f27-raio-x-lead.png', full_page=True)


def bases_e_relatorio(pg):
    pg.goto(CRM + '#/config?secao=bases')
    falha = pg.locator('[data-falha-base=cat]')
    falha.wait_for(timeout=15000)
    conferir('respondeu 503' in falha.inner_text(), '[F27-R05] a falha das CAT na tela das bases')
    pg.goto(CRM + '#/relatorio-funcionamento')
    pg.locator('[data-gerar-relatorio]').click()
    fim = time.time() + 60
    pg.wait_for_timeout(1500)
    while time.time() < fim and (pg.locator('[data-gerando]').count() or not pg.locator('[data-arquivo-relatorio]').count()):
        pg.wait_for_timeout(1500)
    pg.get_by_role('tab', name='Tudo').first.click()
    pg.wait_for_timeout(500)
    bases = pg.locator('[data-secao="Bases locais"]').inner_text()
    conferir('O portal do INSS respondeu 503' in bases, '[F27-R05] a falha das CAT no relatório')
    uso = pg.locator('[data-secao="Uso das fontes no Raio-X (90 dias)"]').inner_text()
    conferir('dívida ativa (PGFN) [pgfn]' in uso, '[F27-R01] o relatório vê a PGFN usada na fila')
    cruz = pg.locator('[data-secao="Cruzamentos entre as bases"] [data-item-relatorio="atencao"]').count()
    conferir(cruz == 0, f'[F27-R04] nenhuma atenção nos cruzamentos: {cruz}')


with sync_playwright() as p:
    lead = dados_de_teste()
    nav = p.chromium.launch()
    pg = nav.new_page(viewport={'width': 1400, 'height': 900})
    pg.on('pageerror', lambda e: erros.append(f'erro na página: {e}'))
    passos = [campanha_nova, base_da_receita, lambda pg: raio_x_do_lead(pg, lead), bases_e_relatorio]
    for passo in passos:
        print('-', getattr(passo, '__name__', 'passo'))
        try:
            passo(pg)
        except Exception as e:  # um passo que quebra não esconde os outros
            erros.append(f'{getattr(passo, "__name__", "passo")}: {e}')
            print('  QUEBROU:', e)
            pg.screenshot(path='/tmp/claude-0/f27-erro.png', full_page=True)
    nav.close()

for e in erros:
    print('  -', e)
print('\nfase 27:', 'PASSOU' if not erros else f'{len(erros)} falha(s)')
sys.exit(1 if erros else 0)
