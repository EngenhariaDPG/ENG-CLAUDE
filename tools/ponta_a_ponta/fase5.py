# Ponta a ponta da fase 5 do acabamento (Eng ERP 1.6 + Eng CRM 2.44, docs/acabamento/fase-5.md): os dois
# programas de verdade, ligados, com o ERP dono do catálogo e do preço. Leva os códigos [F5-R01], [F5-R02],
# [F5-R04], [F5-R05], [F5-R06] e [F5-R07] para o `tools/rastreio.py`. Dados fictícios.
#
# Como rodar: os dois zerados com a pasta do "outro programa" falsa (o atalho F5-R07 abre um script que
# só anota a rota pedida):
#   export ENG_PASTA_OUTRO=/tmp/claude-0/e2e8/outro && bash tools/ponta_a_ponta/zerar.sh
#   python3 tools/ponta_a_ponta/fase5.py
import json, datetime, os, subprocess, sys, time
from playwright.sync_api import sync_playwright

CRM = 'http://127.0.0.1:8788/'
ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
OUTRO = os.environ.get('ENG_PASTA_OUTRO', '/tmp/claude-0/e2e8/outro')
ANOTADO = OUTRO + '/rotas.txt'
erros = []


def api(pg, cmd, args):
    """Chama um comando do programa da página aberta (o mesmo caminho da tela)."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def sql(banco, q):
    return subprocess.run(['psql', '-h', '127.0.0.1', '-U', 'postgres', '-d', banco, '-Atc', q],
                          capture_output=True, text=True, env={'PGPASSWORD': 'eng', 'PATH': '/usr/bin:/bin'}, check=True).stdout.strip()


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def preparar_outro():
    """O "outro programa" falso: `Eng` e `EngERP` só anotam os argumentos (o atalho F5-R07)."""
    os.makedirs(OUTRO, exist_ok=True)
    for nome in ('Eng', 'EngERP'):
        caminho = os.path.join(OUTRO, nome)
        with open(caminho, 'w') as f:
            f.write(f'#!/bin/sh\necho "{nome} $@" >> {ANOTADO}\n')
        os.chmod(caminho, 0o755)
    if os.path.exists(ANOTADO):
        os.remove(ANOTADO)


def anotado():
    time.sleep(0.8)
    return open(ANOTADO).read() if os.path.exists(ANOTADO) else ''


def conversar(erp):
    api(erp, 'crm_conversar', {})


# ---------------------------------------------------------------- preparo
def preparar(crm, erp):
    api(crm, 'escritorio_salvar', {'dados': {'razao_social': 'Engenharia Exemplo Ltda', 'cnpj': '11222333000181',
                                             'cidade': 'Juiz de Fora', 'uf': 'MG'}})
    e = api(crm, 'empresa_criar', {'dados': {'razao_social': 'Condomínio Exemplo', 'cnpj': '98765432000198', 'cidade': 'Juiz de Fora',
                                             'uf': 'MG', 'cliente': True, 'fornecedor': False}})['id']
    serv = next(s for s in api(crm, 'servico_listar', {}) if not s['recorrente'])
    op = api(crm, 'oportunidade_criar', {'dados': {'empresa_id': e, 'titulo': 'Laudo NR-13 da caldeira', 'servico_id': serv['id'],
                                                   'valor_estimado': '1800', 'origem_comercial': 'indicacao'}})['id']
    prop = api(crm, 'proposta_criar', {'oportunidade_id': op})['proposta']['id']
    api(erp, 'integracao_salvar', {'dados': {'endereco': '127.0.0.1:8794', 'chave': 'chave-e2e8-ficticia', 'ligada': True}})
    conversar(erp)
    # um serviço feito no ERP e um contrato ativo do cliente que veio do CRM
    laudo = api(erp, 'servico_salvar', {'dados': {'nome': 'Laudo de vaso de pressão', 'codigo': 'LVP-01', 'preco_base': '2400'}})['id']
    parceiro = int(sql('eng_erp_e2e8', f"SELECT id_erp FROM integracao.vinculo WHERE tipo='cliente' AND id_eng={e}"))
    k = api(erp, 'contrato_salvar', {'dados': {
        'parceiro_id': parceiro, 'titulo': 'PMOC do bloco A', 'tipo': 'recorrente', 'inicio': '2026-11-01', 'fim': '2027-10-31',
        'valor_periodo': '900', 'periodicidade_meses': 1, 'dia_vencimento': 10, 'vence_mes_seguinte': True, 'aviso_dias': 30,
        'indice_reajuste': 'ipca', 'itens': [{'descricao': 'PMOC mensal', 'quantidade': '12', 'unidade': 'mês', 'recorrente': True}]}})
    api(erp, 'contrato_ativar', {'id': k['id']})
    conversar(erp)
    # um serviço do CRM que o ERP não conheceu, com o nome do serviço do ERP (o par da conferência)
    sql('eng_crm_e2e8', "INSERT INTO crm.servico_catalogo (nome, checklist_padrao, docs_obrigatorios) VALUES ('Laudo de vaso de pressão', '[]', '[]')")
    ids = {'empresa': e, 'op': op, 'proposta': prop, 'parceiro': parceiro, 'laudo': laudo, 'contrato': k['id']}
    print('preparado:', ids)
    return ids


# ---------------------------------------------------------------- os requisitos
def catalogo(crm, ids):
    """[F5-R02] o catálogo do CRM só lê, com "Editar no Eng ERP"; [F5-R01] a conferência junta o par."""
    crm.goto(CRM + '#/config/servicos')
    crm.reload()
    crm.locator('[data-servico]').first.wait_for()
    conferir(crm.locator('[data-so-leitura]').count() == 1, '[F5-R02] o catálogo do CRM não diz que é só para ler')
    conferir(crm.get_by_role('button', name='Novo serviço').count() == 0, '[F5-R02] ainda há "Novo serviço" no CRM')
    conferir('LVP-01' in crm.locator('main').inner_text(), '[F5-R02] o serviço do ERP não chegou ao CRM')
    crm.get_by_role('button', name='Editar no Eng ERP').click()
    conferir('EngERP --rota=/catalogo' in anotado(), '[F5-R07] "Editar no Eng ERP" não abriu o catálogo do ERP')
    conf = crm.locator('[data-conferencia]')
    conferir('Laudo de vaso de pressão' in conf.inner_text(), '[F5-R01] a conferência não mostra o par')
    crm.screenshot(path=F + 'f5-1-catalogo.png', full_page=True)
    conf.get_by_role('button', name='Juntar').first.click()
    crm.get_by_role('dialog').get_by_role('button', name='Juntar').click()
    crm.wait_for_timeout(800)
    conferir(crm.locator('[data-conferencia] tbody tr').count() == 0, '[F5-R01] o par não sumiu depois de juntar')
    n = sql('eng_crm_e2e8', "SELECT count(*) FROM crm.servico_catalogo WHERE substituido_por IS NOT NULL AND arquivado_em IS NOT NULL")
    conferir(n == '1', f'[F5-R01] o serviço do CRM não ficou arquivado com a ligação ({n})')
    print('catálogo: só leitura no CRM, conferência junta o par')


def preco(crm, erp, ids):
    """[F5-R04] "Orçar no Eng ERP" é a ação principal; o CRM mostra o orçamento do ERP; sem composição."""
    crm.goto(CRM + f'#/oportunidades/{ids["op"]}')
    cab = crm.locator('header[data-ficha-cabecalho]')
    cab.wait_for()
    crm.wait_for_timeout(500)
    conferir(cab.locator('button.btn-primario').inner_text().strip() == 'Orçar no Eng ERP', '[F5-R04] a principal não é Orçar no Eng ERP')
    cab.locator('button.btn-primario').click()
    crm.get_by_text('Pedido enviado').wait_for()
    # o pedido chega ao ERP na conversa seguinte (tenta algumas vezes: o aviso pode levar um instante)
    entrada = None
    for _ in range(5):
        conversar(erp)
        entrada = next((x for x in api(erp, 'integracao_ver', {})['entradas'] if x['tipo'] == 'orcar' and not x['resolvido_em']), None)
        if entrada:
            break
        time.sleep(1)
    assert entrada, '[F5-R04] o pedido de orçamento não chegou ao ERP'
    orc_id = api(erp, 'integracao_criar_orcamento', {'id': entrada['id']})
    api(erp, 'orcamento_enviar', {'id': orc_id})
    conversar(erp)
    crm.goto(CRM + f'#/oportunidades/{ids["op"]}')
    crm.reload()
    caixa = crm.locator('[data-orcamento-erp]')
    caixa.wait_for()
    crm.wait_for_timeout(500)
    conferir('enviada' in caixa.inner_text(), f'[F5-R04] o CRM não mostra o orçamento do ERP: {caixa.inner_text()!r}')
    crm.screenshot(path=F + 'f5-2-oportunidade.png', full_page=True)
    crm.goto(CRM + f'#/propostas/{ids["proposta"]}')
    crm.locator('header[data-ficha-cabecalho]').wait_for()
    crm.wait_for_timeout(500)
    conferir(crm.get_by_role('tab', name='Composição do preço').count() == 0, '[F5-R04] a proposta ainda mostra a composição do preço')
    print('preço: Orçar no Eng ERP; o orçamento de lá aparece na oportunidade')


def carteira_e_empresa(crm, erp, ids):
    """[F5-R05] a carteira mostra o contrato do ERP; [F5-R06] a empresa veio do CRM, sem o botão."""
    crm.goto(CRM + '#/carteira')
    crm.reload()
    linha = crm.locator('[data-contratos-erp] tbody tr')
    linha.first.wait_for()
    conferir('PMOC do bloco A' in linha.first.inner_text(), '[F5-R05] a carteira não mostra o contrato do ERP')
    linha.first.get_by_role('button', name='Abrir no Eng ERP').click()
    conferir(f'EngERP --rota=/contratos/{ids["contrato"]}' in anotado(), '[F5-R07] o contrato não abriu no ERP')
    crm.screenshot(path=F + 'f5-3-carteira.png', full_page=True)
    erp.goto(ERP + '#/empresa')
    erp.reload()
    erp.locator('[data-do-crm]').wait_for()
    conferir(erp.get_by_role('button', name='Trazer do Eng CRM').count() == 0, '[F5-R06] o botão Trazer do Eng CRM continua')
    nome = api(erp, 'empresa_ver', {})['razao_social']
    conferir(nome == 'Engenharia Exemplo Ltda', f'[F5-R06] a empresa não veio do CRM: {nome!r}')
    print('carteira com o contrato do ERP; a empresa veio do CRM')


def atalhos(crm, erp, ids):
    """[F5-R07] "Abrir no Eng ERP" e "Abrir no Eng CRM" levam à ficha do mesmo cliente."""
    crm.goto(CRM + f'#/empresas/{ids["empresa"]}')
    cab = crm.locator('header[data-ficha-cabecalho]')
    cab.wait_for()
    crm.wait_for_timeout(500)
    cab.get_by_role('button', name='Mais ações').click()
    crm.get_by_role('menuitem', name='Abrir no Eng ERP').click()
    conferir(f'EngERP --rota=/clientes/do-crm/{ids["empresa"]}' in anotado(), '[F5-R07] o CRM não pediu a ficha no ERP')
    # a chegada no ERP: a rota do CRM vira a ficha do parceiro ligado
    erp.goto(ERP + f'#/clientes/do-crm/{ids["empresa"]}')
    erp.wait_for_url(f'**#/clientes/{ids["parceiro"]}', timeout=10000)
    cab = erp.locator('header[data-ficha-cabecalho]')
    cab.wait_for()
    erp.wait_for_timeout(500)
    cab.get_by_role('button', name='Mais ações').click()
    erp.get_by_role('menuitem', name='Abrir no Eng CRM').click()
    conferir(f'Eng --rota=/empresas/{ids["empresa"]}' in anotado(), '[F5-R07] o ERP não pediu a ficha no CRM')
    erp.screenshot(path=F + 'f5-4-erp-cliente.png', full_page=True)
    print('atalhos: CRM → ERP e ERP → CRM na ficha do mesmo cliente')


def main():
    preparar_outro()
    with sync_playwright() as p:
        nav = p.chromium.launch()
        crm = nav.new_page(viewport={'width': 1366, 'height': 900})
        erp = nav.new_page(viewport={'width': 1366, 'height': 900})
        falhas = []
        for pg in (crm, erp):
            pg.on('pageerror', lambda e: falhas.append(str(e)))
        crm.goto(CRM)
        erp.goto(ERP)
        crm.wait_for_load_state('networkidle')
        erp.wait_for_load_state('networkidle')
        ids = preparar(crm, erp)
        catalogo(crm, ids)
        preco(crm, erp, ids)
        carteira_e_empresa(crm, erp, ids)
        atalhos(crm, erp, ids)
        nav.close()
    erros.extend(f'erro na página: {f}' for f in falhas)
    if erros:
        print('\nFALHAS:', *erros, sep='\n  ')
        sys.exit(1)
    print('\nfase 5: tudo conferido [F5-R01] [F5-R02] [F5-R04] [F5-R05] [F5-R06] [F5-R07]')


if __name__ == '__main__':
    main()
