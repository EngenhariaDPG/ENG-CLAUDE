# Ponta a ponta da fase 9 do acabamento (docs/acabamento/fase-9.md): o Cadastro Nacional de Obras (CNO).
#   [F9-R01] ERP: o número do CNO pela ficha da obra, com a máscara; o mesmo número em outra obra é recusado.
#   [F9-R02] ERP: "Conferir no CNO" na ficha baixa o arquivo (da "Receita" de teste), mostra a situação e o
#            responsável; o Hoje avisa da obra com equipamento que ficou paralisada.
#   [F9-R03] Eng CRM: "O que guardar" (cidades, situações, meses); a atualização guarda só as obras de Juiz de
#            Fora; "Atualizar agora" de novo não traz nada novo.
#   [F9-R04] Eng CRM: o Hoje conta as obras novas e leva à lista; a lista mostra a construtora com o telefone
#            da base da Receita; "Tenho interesse" vira oportunidade com origem "Obra nova (CNO)"; "Descartar"
#            com o motivo e "Reabrir".
#
# A "Receita" de teste é um servidor de arquivos com o `cno.zip` de exemplo (`eng-cno-exemplo`, dados fictícios),
# na porta 8795. O ERP e o Eng CRM sobem apontando para ela:
#   cargo build -p eng-cno --bin eng-cno-exemplo
#   export ENG_CNO_URL=http://127.0.0.1:8795/cno.zip ENG_CNO_DIR=/tmp/claude-0/e2e8/cno ENG_CNO_ESPERA_MS=50
#   bash tools/ponta_a_ponta/so-erp.sh && bash tools/ponta_a_ponta/so-crm.sh && python3 tools/ponta_a_ponta/fase9.py
# Dados fictícios.
import datetime, json, os, shutil, subprocess, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
CRM = 'http://127.0.0.1:8788/'
F = '/tmp/claude-0/e2e8/'
RECEITA = F + 'receita-cno/'
EXEMPLO = '/home/claude/src/target/debug/eng-cno-exemplo'
erros = []


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def chamar(pg, cmd, args=None):
    """Chama um comando do programa aberto na página (o mesmo caminho da tela): (código HTTP, resposta)."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args or {}])
    return r[0], (json.loads(r[1]) if r[1] else None)


def api(pg, cmd, args=None):
    s, r = chamar(pg, cmd, args)
    assert s == 200, (cmd, s, r)
    return r


def esperar_trabalho(pg, estado, chave=None, segundos=60):
    """Espera o trabalho em segundo plano acabar (o ERP devolve o estado com `progresso`; o CRM, o progresso)."""
    for _ in range(segundos * 2):
        e = api(pg, estado)
        p = e[chave] if chave else e
        if not p['ativo']:
            return p
        pg.wait_for_timeout(500)
    raise AssertionError(f'{estado}: o trabalho não acabou em {segundos} s')


def campo(raiz, rotulo):
    """O campo de um rótulo (o Campo do kit: o rótulo e o controle no mesmo bloco)."""
    return raiz.locator(f'div:has(> span.rotulo:has-text("{rotulo}"))').locator('input, select, textarea').first


def erp_obras(pg):
    """[F9-R01] a obra com equipamento ganha o número pela ficha; o número repetido é recusado."""
    loc = api(pg, 'parceiro_salvar', {'dados': {'nome': 'Locadora Exemplo da Fase 9', 'cliente': True}})
    obra = api(pg, 'obra_salvar', {'dados': {'nome': 'Edifício Exemplo da Fase 9'}})['resumo']['id']
    tipo = api(pg, 'equipamento_tipo_listar')[0]['id']
    e = api(pg, 'equipamento_salvar', {'dados': {'parceiro_id': loc['id'], 'tipo_id': tipo, 'identificacao': 'Elevador 9', 'campos': {}}})
    api(pg, 'equipamento_levar', {'id': e['resumo']['id'], 'ida': {'obra_id': obra, 'liberacao_inicial': datetime.date.today().isoformat()}})
    pg.goto(ERP + f'#/obras/{obra}')
    pg.locator('[data-no-cno]').wait_for()
    conferir(pg.locator('[data-no-cno]').get_by_text('Ponha o número do CNO').count() == 1, '[F9-R01] a ficha sem número não explica o que fazer')
    pg.locator('input[data-cno]').fill('90.000.00000/02')
    pg.get_by_role('button', name='Gravar a obra').click()
    pg.wait_for_timeout(1000)
    conferir(api(pg, 'obra_ver', {'id': obra})['resumo']['dados']['cno'] == '900000000002', '[F9-R01] o número não gravou sem a máscara')
    conferir(pg.locator('[data-no-cno]').get_by_text('90.000.00000/02').count() == 1, '[F9-R01] a ficha não mostra o número com a máscara')
    s, r = chamar(pg, 'obra_salvar', {'dados': {'nome': 'Outra obra', 'cno': '900000000002'}})
    conferir(s != 200 and 'já está na obra' in json.dumps(r, ensure_ascii=False), f'[F9-R01] o número repetido não foi recusado ({s} {r})')
    s, r = chamar(pg, 'obra_salvar', {'dados': {'nome': 'Outra obra', 'cno': '9000000002'}})
    conferir(s != 200 and '12 algarismos' in json.dumps(r, ensure_ascii=False), f'[F9-R01] o número curto não foi recusado ({s} {r})')
    print('ERP: o número do CNO na ficha da obra')
    return obra


def erp_conferir(pg, obra):
    """[F9-R02] "Conferir no CNO" na ficha; a situação, o responsável e o aviso do Hoje."""
    card = pg.locator('[data-no-cno]')
    card.get_by_role('button', name='Conferir no CNO').click()
    esperar_trabalho(pg, 'obra_cno_estado', 'progresso')
    card.get_by_text('Paralisada').first.wait_for(timeout=10000)
    conferir(card.get_by_text('INCORPORADORA EXEMPLO S.A. (CNPJ 44.555.666/0001-50)').count() == 1, '[F9-R02] a ficha não mostra o responsável')
    conferir(pg.locator('input[data-cno]').input_value() == '90.000.00000/02', '[F9-R01] o campo não mostra o número com a máscara')
    conferir(card.get_by_text('Desde 20/11/2026').count() == 1, '[F9-R02] a ficha não mostra a data da situação')
    pg.screenshot(path=F + 'f9-1-erp-ficha-cno.png', full_page=True)
    pg.goto(ERP)
    pg.wait_for_timeout(1500)
    conferir(pg.get_by_text('Obra Edifício Exemplo da Fase 9: paralisada no CNO').count() > 0, '[F9-R02] o Hoje não avisa a obra paralisada')
    pg.screenshot(path=F + 'f9-2-erp-hoje.png')
    print('ERP: a conferência no CNO e o aviso do Hoje')


def crm_escolhas(pg):
    """[F9-R03] "O que guardar" pela tela: Juiz de Fora, ativas e paralisadas, início nos últimos 24 meses."""
    pg.goto(CRM + '#/obras-cno')
    pg.get_by_role('button', name='O que guardar').click()
    m = pg.locator('[role=dialog]')
    m.wait_for()
    campo(m, 'Cidades').fill('Juiz de Fora/MG')
    m.get_by_label('Paralisada').check()
    # desde a fase 30 o padrão é qualquer início (F30-R01); este teste escolhe os 24 meses
    campo(m, 'Início nos últimos').fill('24')
    m.get_by_role('button', name='Salvar').click()
    pg.wait_for_timeout(800)
    c = api(pg, 'obra_cno_painel')['config']
    conferir(c['cidades'] == [{'uf': 'MG', 'nome': 'Juiz de Fora'}] and c['situacoes'] == ['ativa', 'paralisada'] and c['meses'] == 24,
             f'[F9-R03] as escolhas não gravaram ({c})')
    print('Eng CRM: as escolhas do que guardar')


def construtora_na_receita():
    """A construtora da obra 1 na base da Receita (CNPJ) do Eng CRM de teste, com o telefone e o e-mail."""
    sql = ("SET search_path = crm, public; INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, cnae_principal, uf, municipio, "
           "telefone1, email) VALUES ('11222333000181', 11222333, 4120400, 'MG', 4733, '3232150000', 'contato@construtoraexemplo.com.br')")
    subprocess.run(['psql', '-h', '127.0.0.1', '-U', 'postgres', '-d', 'eng_crm_e2e8', '-qc', sql], check=True, env={**os.environ, 'PGPASSWORD': 'eng'})


def crm_hoje(pg):
    """[F9-R03] a atualização (pela API, com a lista fechada); [F9-R04] o Hoje conta as novas e leva à lista."""
    pg.goto(CRM)
    api(pg, 'obra_cno_atualizar')
    p = esperar_trabalho(pg, 'obra_cno_estado')
    conferir(not p['erro'] and '3 obra(s)' in (p['resultado'] or ''), f'[F9-R03] a atualização não guardou as 3 obras de Juiz de Fora ({p})')
    pg.reload()
    pg.wait_for_timeout(2000)
    aviso = pg.get_by_text('3 obras novas no CNO')
    conferir(aviso.count() > 0, '[F9-R04] o Hoje não conta as 3 obras novas')
    pg.screenshot(path=F + 'f9-3-crm-hoje.png')
    pg.goto(CRM + '#/obras-cno')
    pg.locator('tr[data-cno]').first.wait_for()
    print('Eng CRM: a atualização e o Hoje')


def crm_lista(pg):
    """[F9-R04] a lista: a cidade, o início, a área, a situação, a construtora e o contato; a pessoa física."""
    linhas = pg.locator('tr[data-cno]')
    conferir(linhas.count() == 3, f'[F9-R04] a aba Novas não tem as 3 obras ({linhas.count()})')
    um = pg.locator('tr[data-cno="900000000001"]')
    texto = um.inner_text()
    for esperado in ['RESIDENCIAL EXEMPLO TORRE A', 'JUIZ DE FORA/MG', '01/10/2026', 'CONSTRUTORA EXEMPLO LTDA', '(32) 3215-0000',
                     'contato@construtoraexemplo.com.br', '1.501 m²', 'Ativa']:
        conferir(esperado in texto, f'[F9-R04] a obra 1 não mostra "{esperado}" ({texto!r})')
    conferir('Pessoa física' in pg.locator('tr[data-cno="900000000003"]').inner_text(), '[F9-R04] a obra de pessoa física não avisa')
    conferir(pg.locator('tr[data-cno="900000000003"]').get_by_role('button', name='Tenho interesse').count() == 0,
             '[F9-R04] a obra de pessoa física oferece "Tenho interesse"')
    pg.screenshot(path=F + 'f9-4-crm-obras-do-cno.png', full_page=True)


def crm_decisoes(pg):
    """[F9-R04] "Descartar" com o motivo, "Reabrir" e "Tenho interesse" (a oportunidade com a origem)."""
    pg.locator('tr[data-cno="900000000002"]').get_by_role('button', name='Descartar').click()
    m = pg.locator('[role=dialog]')
    campo(m, 'Motivo').fill('Obra parada')
    m.get_by_role('button', name='Descartar').click()
    pg.wait_for_timeout(800)
    pg.get_by_role('tab', name='Descartadas').or_(pg.get_by_role('button', name='Descartadas')).first.click()
    pg.wait_for_timeout(800)
    d = pg.locator('tr[data-cno="900000000002"]')
    conferir(d.count() == 1 and 'Obra parada' in d.inner_text(), '[F9-R04] a descartada não está na aba com o motivo')
    d.get_by_role('button', name='Reabrir').click()
    pg.wait_for_timeout(800)
    conferir(pg.locator('tr[data-cno]').count() == 0, '[F9-R04] "Reabrir" não tirou a obra das descartadas')
    pg.get_by_role('tab', name='Novas').or_(pg.get_by_role('button', name='Novas')).first.click()
    pg.wait_for_timeout(800)
    pg.locator('tr[data-cno="900000000001"]').get_by_role('button', name='Tenho interesse').click()
    m = pg.locator('[role=dialog]')
    pg.wait_for_timeout(600)
    campo(m, 'Serviço do catálogo').select_option(index=1)
    m.get_by_role('button', name='Criar oportunidade').click()
    pg.wait_for_url('**/#/oportunidades/*', timeout=10000)
    pg.wait_for_timeout(1000)
    conferir(pg.get_by_text('Obra nova (CNO)').count() > 0, '[F9-R04] a oportunidade não mostra a origem "Obra nova (CNO)"')
    conferir(pg.get_by_text('Construtora Exemplo Ltda').count() > 0, '[F9-R04] a oportunidade não é da construtora')
    pg.screenshot(path=F + 'f9-5-crm-oportunidade.png', full_page=True)
    print('Eng CRM: descartar, reabrir e "Tenho interesse"')


def crm_de_novo(pg):
    """[F9-R03] "Atualizar agora" de novo: nada novo, e a obra com interesse continua com interesse."""
    pg.goto(CRM + '#/obras-cno')
    pg.get_by_role('button', name='Atualizar agora').click()
    pg.get_by_text('0 nova(s)').wait_for(timeout=30000)
    p = api(pg, 'obra_cno_painel', {'filtro': {'marcacao': 'interesse'}})
    conferir([o['cno'] for o in p['obras']] == ['900000000001'] and p['novas'] == 2, f'[F9-R03] a atualização desfez a decisão ({p["novas"]}, {p["obras"]})')
    print('Eng CRM: a atualização seguinte não desfaz o interesse')


def main():
    shutil.rmtree(RECEITA, ignore_errors=True)
    os.makedirs(RECEITA)
    subprocess.run([EXEMPLO, RECEITA + 'cno.zip'], check=True)
    construtora_na_receita()
    servidor = subprocess.Popen([sys.executable, '-m', 'http.server', '8795', '-d', RECEITA], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        with sync_playwright() as p:
            b = p.chromium.launch()
            pg = b.new_page(viewport={'width': 1366, 'height': 768})
            pg.goto(ERP)
            pg.wait_for_timeout(1500)
            obra = erp_obras(pg)
            erp_conferir(pg, obra)
            crm = b.new_page(viewport={'width': 1366, 'height': 768})
            crm.goto(CRM)
            crm.wait_for_timeout(1500)
            crm_escolhas(crm)
            crm_hoje(crm)
            crm_lista(crm)
            crm_decisoes(crm)
            crm_de_novo(crm)
            b.close()
    finally:
        servidor.terminate()
    if erros:
        print('FALHAS:', *erros, sep='\n  ')
        sys.exit(1)
    print('fase 9: tudo conferido [F9-R01] [F9-R02] [F9-R03] [F9-R04]')


if __name__ == '__main__':
    main()
