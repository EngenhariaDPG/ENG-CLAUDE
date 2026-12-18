# Ponta a ponta da fase 26 (docs/acabamento/fase-26.md): o relatório de funcionamento.
#   [F26-R01] Configurações › Sistema abre a tela; "Gerar relatório" roda em segundo plano, mostra as falhas e as
#             atenções, as abas filtram e o arquivo .md fica na pasta de diagnóstico;
#   [F26-R02..R05] as seções do programa, das integrações, das bases, dos cruzamentos e do uso aparecem;
#   [F26-R06] com o teste ao vivo marcado, a seção do teste traz um item por fonte (a internet daqui é limitada:
#             o teste confere que termina e que cada fonte vira um item, não que todas respondem).
# O arquivo não pode ter dado de cliente: os nomes e os números fictícios abaixo não podem aparecer nele.
#   (cd app && pnpm build) && cargo build --bin eng && bash tools/ponta_a_ponta/so-crm.sh && python3 tools/ponta_a_ponta/fase26.py
import os, subprocess, sys, time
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
                    'SET search_path = crm, base, public; ' + ' '.join(comandos)], check=True,
                   env={**os.environ, 'PGPASSWORD': 'eng'})


def dados_de_teste():
    """Uma empresa fictícia na base da Receita de MG, a mesma no CRM e uma dívida na PGFN que cruza com ela."""
    sql([
        "INSERT INTO receita_importacao (uf, mes, estabelecimentos) VALUES ('MG', '2026-11', 1) ON CONFLICT DO NOTHING;",
        "INSERT INTO receita_empresa (cnpj_basico, razao_social, natureza_juridica, capital_social, porte) "
        "VALUES (11222333, 'CONSTRUTORA FICTICIA LTDA', 2062, 100000, '05') ON CONFLICT DO NOTHING;",
        "INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, matriz, cnae_principal, uf, municipio, telefone1) "
        "VALUES ('11222333000181', 11222333, true, 4120400, 'MG', 4733, '3232159999') ON CONFLICT DO NOTHING;",
        "INSERT INTO empresa (codigo, razao_social, cnpj, cidade, uf) "
        "VALUES ('E-F26', 'CLIENTE FICTICIO', '11222333000181', 'Juiz de Fora', 'MG');",
        "INSERT INTO pgfn_divida (cnpj, sistema, inscricoes, valor, ajuizadas) VALUES ('11222333000181', 'fgts', 1, 1000, 0);",
        "INSERT INTO base_publica (fonte, referencia, registros, importado_em) VALUES ('pgfn', 'PGFN teste', 1, now());",
    ])


def esperar_relatorio(pg, segundos):
    """Espera a geração terminar (o botão volta a "Gerar relatório")."""
    fim = time.time() + segundos
    pg.wait_for_timeout(1500)
    while time.time() < fim:
        if pg.locator('[data-gerando]').count() == 0 and pg.locator('[data-arquivo-relatorio]').count():
            return True
        pg.wait_for_timeout(2000)
    return False


def arquivo(pg):
    """O caminho do arquivo mostrado na tela."""
    return pg.locator('[data-arquivo-relatorio] .font-mono').inner_text().strip()


def sem_dado_de_cliente(caminho):
    """[F26-R01] O arquivo não tem os nomes nem os números fictícios."""
    texto = open(caminho, encoding='utf-8').read()
    for dado in ['FICTICI', '11222333', '11.222.333', '3232159999']:
        conferir(dado not in texto, f'[F26-R01] o arquivo mostrou {dado}')
    return texto


def relatorio_sem_teste(pg):
    pg.goto(CRM + '#/config?secao=sistema')
    pg.locator('[data-abrir-relatorio]').click()
    pg.locator('[data-gerar-relatorio]').wait_for()
    conferir('/relatorio-funcionamento' in pg.url, f'[F26-R01] o atalho abre a tela: {pg.url}')
    pg.locator('[data-gerar-relatorio]').click()
    conferir(esperar_relatorio(pg, 60), '[F26-R01] o relatório terminou em 60 s')
    falhas = int(pg.locator('[data-falhas]').inner_text().replace('.', ''))
    atencoes = int(pg.locator('[data-atencoes]').inner_text().replace('.', ''))
    conferir(falhas + atencoes > 0, '[F26-R01] o banco de teste tem falhas e atenções')
    # a aba padrão só mostra falhas e atenções; "Tudo" mostra as seis seções
    so_problemas = {pg.locator('[data-item-relatorio]').nth(i).get_attribute('data-item-relatorio')
                    for i in range(pg.locator('[data-item-relatorio]').count())}
    conferir(so_problemas <= {'falha', 'atencao'}, f'[F26-R01] a aba Falhas e atenções: {so_problemas}')
    pg.get_by_role('tab', name='Tudo').first.click()
    pg.wait_for_timeout(500)
    secoes = [s.get_attribute('data-secao') for s in pg.locator('[data-secao]').all()]
    for s in ['Programa e computador', 'Integrações configuradas', 'Bases locais', 'Cruzamentos entre as bases',
              'Uso das fontes no Raio-X (90 dias)', 'Teste ao vivo das fontes']:
        conferir(s in secoes, f'[F26-R02..R05] a seção {s}')
    cruz = pg.locator('[data-secao="Cruzamentos entre as bases"]').inner_text()
    conferir('Dívida ativa da União (PGFN) × base da Receita' in cruz and '1 de 1' in cruz,
             '[F26-R04] a PGFN cruza com a Receita (1 de 1)')
    pg.screenshot(path='/tmp/claude-0/f26-relatorio.png', full_page=True)
    caminho = arquivo(pg)
    conferir(os.path.isfile(caminho), f'[F26-R01] o arquivo gravado: {caminho}')
    if os.path.isfile(caminho):
        texto = sem_dado_de_cliente(caminho)
        conferir('## O que precisa de atenção' in texto and 'Teste ao vivo das fontes: não' in texto,
                 '[F26-R01] o resumo no topo do arquivo')


def relatorio_com_teste(pg):
    pg.locator('[data-ao-vivo]').check()
    pg.locator('[data-cnpj-teste]').wait_for()
    pg.locator('[data-gerar-relatorio]').click()
    conferir(esperar_relatorio(pg, 600), '[F26-R06] o teste ao vivo terminou em 10 min')
    pg.get_by_role('tab', name='Tudo').first.click()
    pg.wait_for_timeout(500)
    teste = pg.locator('[data-secao="Teste ao vivo das fontes"] [data-item-relatorio]').count()
    conferir(teste >= 30, f'[F26-R06] um item por fonte no teste ao vivo: {teste}')
    texto = pg.locator('[data-secao="Teste ao vivo das fontes"]').inner_text()
    for t in ['Empresa de teste', 'Receita: mês mais novo', 'CNO: arquivo', 'Portal: Dívida ativa', 'Licitações abertas (PNCP)']:
        conferir(t in texto, f'[F26-R06] o teste {t}')
    pg.screenshot(path='/tmp/claude-0/f26-ao-vivo.png', full_page=True)
    caminho = arquivo(pg)
    if os.path.isfile(caminho):
        texto = sem_dado_de_cliente(caminho)
        conferir('Teste ao vivo das fontes: sim' in texto, '[F26-R06] o arquivo diz que o teste foi feito')


with sync_playwright() as p:
    dados_de_teste()
    nav = p.chromium.launch()
    pg = nav.new_page(viewport={'width': 1400, 'height': 900})
    pg.on('pageerror', lambda e: erros.append(f'erro na página: {e}'))
    for passo in (relatorio_sem_teste, relatorio_com_teste):
        print('-', passo.__name__)
        try:
            passo(pg)
        except Exception as e:  # um passo que quebra não esconde os outros
            erros.append(f'{passo.__name__}: {e}')
            print('  QUEBROU:', e)
            pg.screenshot(path=f'/tmp/claude-0/f26-{passo.__name__}-erro.png', full_page=True)
    nav.close()

for e in erros:
    print('  -', e)
print('\nfase 26:', 'PASSOU' if not erros else f'{len(erros)} falha(s)')
sys.exit(1 if erros else 0)
