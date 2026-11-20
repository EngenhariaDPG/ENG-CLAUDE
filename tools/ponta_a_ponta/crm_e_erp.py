# Ponta a ponta do ERP 0.7 + Eng CRM 2.38, os dois programas de verdade (dados fictícios):
# no CRM, um cliente, uma venda fechada (proposta aceita) e uma oportunidade
# com "Orçar no ERP" clicado na tela; o Gestão antigo com um contrato e uma conta. No ERP, a tela
# "Do Eng CRM": ligar, a carga, a caixa de entrada, abrir contrato e orçamento, os avisos de volta
# (a oportunidade vai para Proposta no CRM), importar o Gestão e o card do Início.
import json, datetime, subprocess, time, sys
from playwright.sync_api import sync_playwright
CRM = 'http://127.0.0.1:8788/'
ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
hoje = datetime.date.today()
erros = []

def api(pg, cmd, args):
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None

def sql(banco, q):
    return subprocess.run(['psql', '-h', '127.0.0.1', '-U', 'postgres', '-d', banco, '-Atc', q],
                          capture_output=True, text=True, env={'PGPASSWORD': 'eng'}, check=True).stdout.strip()

def preparar_crm(pg):
    c = api(pg, 'empresa_criar', {'dados': {'razao_social': 'Condomínio Exemplo', 'cnpj': '98765432000198', 'cidade': 'Juiz de Fora', 'uf': 'MG', 'cliente': True, 'fornecedor': False}})
    s = api(pg, 'servico_listar', {})
    lista = s if isinstance(s, list) else s.get('servicos', s)
    rec = next(x for x in lista if x.get('recorrente'))
    avulso = next(x for x in lista if not x.get('recorrente'))
    venda = api(pg, 'oportunidade_criar', {'dados': {'empresa_id': c['id'], 'titulo': 'PMOC do bloco B', 'servico_id': rec['id'], 'valor_estimado': '1400', 'origem_comercial': 'indicacao'}})
    p = api(pg, 'proposta_criar', {'oportunidade_id': venda['id']})['proposta']
    api(pg, 'proposta_item_salvar', {'id': p['id'], 'dados': {'servico_id': rec['id'], 'descricao': 'PMOC mensal', 'qtd': 1, 'valor_unitario': '900'}})
    api(pg, 'proposta_item_salvar', {'id': p['id'], 'dados': {'servico_id': avulso['id'], 'descricao': 'Implantação', 'qtd': 1, 'valor_unitario': '500'}})
    api(pg, 'proposta_enviar', {'id': p['id']})
    api(pg, 'proposta_aceitar', {'id': p['id'], 'dados': {'canal': 'whatsapp', 'por': 'Maria Exemplo', 'em': hoje.isoformat()}})
    orcar = api(pg, 'oportunidade_criar', {'dados': {'empresa_id': c['id'], 'titulo': 'Laudo NR-13 da caldeira', 'servico_id': rec['id'], 'valor_estimado': '1800', 'origem_comercial': 'indicacao'}})
    # o Gestão antigo (só leitura no CRM): um contrato ativo e uma conta em aberto
    sql('eng_crm_e2e8', f"""INSERT INTO financeiro.contrato (codigo, empresa_id, servico_id, categoria_id, objeto, valor_mensal, dia_vencimento,
        inicio, fim, primeira_competencia, status, reajuste_indice) VALUES ('CT-0001', {c['id']}, {rec['id']}, 1, 'Manutenção do bloco A', 700, 5,
        '2025-03-01', '2027-02-28', '2025-03', 'ativo', 'ipca');
        INSERT INTO financeiro.titulo (codigo, tipo, descricao, empresa_id, competencia, valor, vencimento, status)
        VALUES ('TIT-0009', 'receber', 'PMOC out/2026', {c['id']}, '2026-10', 700, '2026-11-05', 'aberto')""")
    print('CRM preparado: venda', venda['id'], 'orçar', orcar['id'], 'serviço', rec['nome'])
    return venda['id'], orcar['id']

def orcar_na_tela(pg, op):
    pg.goto(CRM + f'#/oportunidades/{op}')
    # 2.44 (F5-R04): com o Eng ERP ligado, "Orçar no Eng ERP" é a ação principal da oportunidade
    pg.locator('header[data-ficha-cabecalho] button.btn-primario', has_text='Orçar no Eng ERP').click()
    pg.wait_for_timeout(1500)
    pg.screenshot(path=F + '1-crm-orcar.png')
    print('CRM: Orçar no ERP clicado')

def ligar(pg):
    pg.goto(ERP + '#/crm')
    pg.get_by_text('Conexão').wait_for()
    pg.locator('input').nth(0).fill('127.0.0.1:8794')
    pg.locator('input[type=password]').fill('errada')
    pg.get_by_role('button', name='Ligar').click()
    pg.wait_for_timeout(1500)
    assert pg.get_by_text('desligado').count() == 1, 'chave errada não liga'
    pg.locator('input[type=password]').fill('chave-e2e8-ficticia')
    pg.get_by_role('button', name='Ligar').click()
    pg.get_by_text('ligado', exact=True).wait_for()
    # ligado com o Gestão ainda não importado: a janela pergunta uma vez; "Agora não" fecha
    pg.get_by_text('Dados do antigo Eng Gestão').first.wait_for(timeout=10000)
    pg.get_by_role('button', name='Agora não').click()
    pg.wait_for_timeout(3000)
    pg.screenshot(path=F + '2-erp-caixa.png', full_page=True)
    t = api(pg, 'integracao_ver', {})
    tipos = sorted(e['tipo'] for e in t['entradas'] if not e['resolvido_em'])
    assert tipos == ['orcar', 'venda'], tipos
    nomes = sql('eng_erp_e2e8', "SELECT string_agg(nome, ', ' ORDER BY nome) FROM cadastro.parceiro")
    assert nomes == 'Condomínio Exemplo', nomes
    print('ERP ligado: caixa', tipos, '| parceiros:', nomes)

def abrir(pg, botao, rota):
    pg.goto(ERP + '#/crm')
    pg.get_by_role('button', name=botao).first.click()
    pg.wait_for_url(f'**#/{rota}/*')
    pg.wait_for_timeout(800)
    return int(pg.url.rsplit('/', 1)[1])

def avisos_de_volta(pg, op_orcar):
    ct = abrir(pg, 'Abrir contrato', 'contratos')
    pg.screenshot(path=F + '3-erp-contrato.png', full_page=True)
    api(pg, 'contrato_ativar', {'id': ct})
    orc = abrir(pg, 'Fazer o orçamento', 'orcamentos')
    pg.screenshot(path=F + '4-erp-orcamento.png', full_page=True)
    api(pg, 'orcamento_enviar', {'id': orc})
    pg.goto(ERP + '#/crm')
    pg.get_by_role('button', name='Conversar agora').click()
    pg.wait_for_timeout(3000)
    pg.goto(ERP + '#/crm')
    pg.get_by_text('Avisos mandados').wait_for()
    pg.wait_for_timeout(800)
    pg.screenshot(path=F + '5-erp-avisos.png', full_page=True)
    saidas = {(s['tipo'], s['situacao']) for s in api(pg, 'integracao_ver', {})['saidas']}
    assert ('contrato', 'recebido') in saidas and ('proposta', 'recebido') in saidas, saidas
    est = sql('eng_crm_e2e8', f"SELECT estagio || ' ' || valor_estimado FROM oportunidade WHERE id={op_orcar}")
    assert est.startswith('proposta'), est
    print('avisos entregues:', sorted(saidas), '| CRM: oportunidade orçada em', est)

def gestao(pg):
    # a janela do Gestão: volta numa sessão nova, importa uma vez e nunca mais aparece
    pg.evaluate("() => sessionStorage.clear()")
    pg.goto(ERP + '#/crm'); pg.reload()
    pg.get_by_role('button', name='Importar agora').click()
    pg.get_by_text('contrato(s) e').wait_for()
    pg.screenshot(path=F + '6-erp-gestao.png', full_page=True)
    pg.locator('button.btn-primario', has_text='Fechar').click()
    r = sql('eng_erp_e2e8', "SELECT count(*) FROM contrato.contrato WHERE status='rascunho' AND observacoes LIKE 'Importado do Eng Gestão%'")
    t = sql('eng_erp_e2e8', "SELECT count(*) FROM financeiro.titulo WHERE observacoes LIKE 'Importado do Eng Gestão%'")
    assert (r, t) == ('1', '1'), (r, t)
    pg.evaluate("() => sessionStorage.clear()")
    pg.goto(ERP + '#/'); pg.reload(); pg.wait_for_timeout(2500)
    assert pg.get_by_text('Dados do antigo Eng Gestão').count() == 0, 'não pergunta de novo'
    pg.goto(ERP + '#/crm'); pg.wait_for_timeout(2000)
    assert pg.get_by_text('Eng Gestão').count() == 0, 'some da tela depois de importar'
    api(pg, 'crm_importar_legado', {})
    r2 = sql('eng_erp_e2e8', "SELECT count(*) FROM contrato.contrato WHERE observacoes LIKE 'Importado do Eng Gestão%'")
    assert r2 == '1', r2
    print('Gestão: janela uma vez, 1 contrato rascunho e 1 conta no Financeiro; depois some e não repete')

with sync_playwright() as p:
    b = p.chromium.launch()
    crm = b.new_page(viewport={'width': 1360, 'height': 900})
    erp = b.new_page(viewport={'width': 1360, 'height': 900})
    for pg in (crm, erp):
        pg.on('pageerror', lambda e: erros.append(str(e)))
    crm.goto(CRM); crm.wait_for_timeout(4000)
    erp.goto(ERP); erp.wait_for_timeout(4000)
    st = api(erp, 'complemento_status', {})
    # o complemento Financeiro tem de estar ligado (a versão muda a cada entrega, por isso não é fixada)
    assert st['ligado'] and st['versao'], st
    api(erp, 'empresa_salvar', {'dados': {'razao_social': 'Engenharia Exemplo Ltda', 'regime_tributario': 'simples', 'anexo_simples': 'III'}})
    venda, orcar = preparar_crm(crm)
    orcar_na_tela(crm, orcar)
    time.sleep(4)  # o CRM só entrega o que tem mais de 3 s
    ligar(erp)
    avisos_de_volta(erp, orcar)
    gestao(erp)
    erp.goto(ERP + '#/'); erp.wait_for_timeout(1500)
    erp.screenshot(path=F + '7-erp-inicio.png')
    crm.goto(CRM + f'#/oportunidades/{orcar}'); crm.reload(); crm.wait_for_timeout(2500)
    crm.screenshot(path=F + '8-crm-oportunidade.png', full_page=True)
    print('erros de página:', erros)
    b.close()
