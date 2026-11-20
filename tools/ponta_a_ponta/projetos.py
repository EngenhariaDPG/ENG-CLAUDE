# Ponta a ponta do ERP 1.2 (projetos) + Financeiro 1.3 no navegador, com dados fictícios: cliente →
# "Novo projeto", o cronograma montado na tela (grupo, etapas, predecessoras, marco), salvar, linha de
# base e o Gantt; ligar um orçamento e ver o contrato dele entrar sozinho; os documentos que faltam; a
# despesa lançada no projeto pelo Financeiro e o resultado; a situação (começar, pausar com motivo); o
# projeto no contrato; a lista e o Hoje. Sobe só o ERP com o complemento (so-erp.sh). Fotos em
# /tmp/claude-0/e2e8/prj-*.png.
import json, datetime, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
hoje = datetime.date.today()
erros = []


def api(pg, cmd, args):
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def preparar(pg):
    st = api(pg, 'complemento_status', {})
    assert st['ligado'] and st['versao'] == '1.4.0', st
    api(pg, 'empresa_salvar', {'dados': {'razao_social': 'Engenharia Exemplo Ltda'}})
    c = api(pg, 'parceiro_salvar', {'dados': {'nome': 'Condomínio Exemplo', 'cliente': True}})
    o = api(pg, 'orcamento_novo', {})
    o.update({'parceiro_id': c['id'], 'titulo': 'Inspeção NR-13 da caldeira 2'})
    o['opcoes'][0]['itens'] = [{'descricao': 'Laudo NR-13', 'quantidade': '1', 'preco_unitario': '3000', 'exige_art': True,
                                'documentos': [{'nome': 'Laudo NR-13', 'tipo': 'gera'}]}]
    o = api(pg, 'orcamento_salvar', {'dados': o})
    return c['id'], o['id']


def novo_projeto(pg, cliente):
    pg.goto(ERP + f'#/clientes/{cliente}')
    pg.get_by_text('Nenhum projeto.').wait_for()
    pg.locator('section.card', has_text='Projetos').get_by_role('button', name='Novo projeto').click()
    dlg = pg.get_by_role('dialog')
    dlg.locator('input[placeholder^="Ex.: Inspeção"]').fill('Inspeção da caldeira 2')
    dlg.locator('input[type=date]').nth(1).fill((hoje + datetime.timedelta(days=21)).isoformat())
    dlg.get_by_role('button', name='Criar o projeto').click()
    pg.wait_for_url('**#/projetos/*')
    pg.get_by_text('Próximas etapas').wait_for()
    return int(pg.url.rsplit('/', 1)[1])


def etapa(pg, linha, nome, dias=None, deps=None):
    pg.locator(f'input[aria-label="Nome da etapa {linha}"]').fill(nome)
    if dias is not None:
        pg.locator(f'input[aria-label="Duração da etapa {linha}"]').fill(str(dias))
    if deps is not None:
        campo = pg.locator(f'input[aria-label="Predecessoras da etapa {linha}"]')
        campo.fill(deps)
        campo.blur()


def cronograma(pg, pid):
    pg.get_by_role('tab', name='Cronograma').click()
    mais = pg.get_by_role('button', name='+ Etapa')
    for _ in range(4):
        mais.click()
    pg.get_by_role('button', name='+ Marco').click()
    # 1 Campo (grupo), 2 Vistoria, 3 Ensaio (dentro), 4 Fotos, 5 Entrega (marco)
    pg.locator('input[aria-label="Nome da etapa 2"]').click()
    pg.get_by_title('Recuar (entrar no grupo de cima)').click()
    pg.locator('input[aria-label="Nome da etapa 3"]').click()
    pg.get_by_title('Recuar (entrar no grupo de cima)').click()
    etapa(pg, 1, 'Campo')
    etapa(pg, 2, 'Vistoria', 2, '')
    etapa(pg, 3, 'Ensaio de pressão', 3, '2')
    etapa(pg, 4, 'Laudo e ART', 2, '3')
    etapa(pg, 5, 'Entrega ao cliente', None, '4')
    pg.wait_for_timeout(1200)
    pg.get_by_role('button', name='Salvar o cronograma').click()
    pg.get_by_text('não salvo').wait_for(state='detached')
    pg.get_by_role('button', name='Guardar linha de base').click()
    pg.wait_for_timeout(1000)
    pg.screenshot(path=F + 'prj-1-cronograma.png', full_page=True)
    p = api(pg, 'projeto_ver', {'id': pid})
    c = p['calculo']['etapas']
    assert [e['grupo'] for e in c] == [True, False, False, False, False], c
    assert all(e['critica'] for e in c[1:]), 'uma corrente só: tudo crítico'
    assert p['cronograma'][4]['base_fim'] == c[4]['fim'], 'linha de base guardada'
    assert pg.locator('svg[aria-label="Gráfico de Gantt do cronograma"] path[marker-end]').count() == 3, 'três setas'
    print('cronograma: 5 linhas (1 grupo, 1 marco), caminho crítico e linha de base; fim', c[4]['fim'])


def ligar_e_contrato(pg, pid, orc):
    pg.get_by_role('tab', name='Orçamentos, contratos e OS').click()
    pg.get_by_label('Qual').select_option(str(orc))
    pg.get_by_role('button', name='Ligar', exact=True).click()
    pg.get_by_text('Inspeção NR-13 da caldeira 2').first.wait_for()
    api(pg, 'orcamento_aceitar', {'id': orc, 'aceite': {'opcao': 0, 'por': 'Ana Exemplo'}})
    d = api(pg, 'contrato_do_orcamento', {'orcamento_id': orc})
    d['parcelas_avulsas'] = [{'descricao': 'Na entrega', 'valor': '3000', 'vencimento': (hoje + datetime.timedelta(days=21)).isoformat()}]
    ct = api(pg, 'contrato_salvar', {'dados': d})
    api(pg, 'contrato_ativar', {'id': ct['id']})
    pg.reload()
    pg.get_by_role('tab', name='Orçamentos, contratos e OS').click()
    pg.get_by_text('veio de outro').wait_for()
    pg.screenshot(path=F + 'prj-2-itens.png', full_page=True)
    print('orçamento ligado pela tela; o contrato dele entrou sozinho')
    return ct['id']


def documentos_financeiro(pg):
    pg.get_by_role('tab', name='Documentos').click()
    pg.get_by_text('2 faltando').wait_for()
    pg.screenshot(path=F + 'prj-3-documentos.png', full_page=True)
    pg.get_by_role('tab', name='Financeiro').click()
    pg.get_by_role('button', name='Lançar despesa').click()
    dlg = pg.get_by_role('dialog')
    dlg.locator('input').nth(0).fill('Laboratório Exemplo')
    dlg.locator('input').nth(1).fill('Ensaio de líquido penetrante')
    dlg.locator('input').nth(3).fill('350')
    dlg.get_by_role('button', name='Lançar').click()
    pg.get_by_text('Ensaio de líquido penetrante').wait_for()
    pg.wait_for_timeout(800)
    pg.screenshot(path=F + 'prj-4-financeiro.png', full_page=True)
    print('Financeiro: despesa lançada no projeto e no resultado')


def situacao_e_telas(pg, pid, ct):
    pg.get_by_role('button', name='Começar').click()
    pg.get_by_role('dialog').get_by_role('button', name='Confirmar').click()
    pg.get_by_text('em andamento', exact=True).first.wait_for()
    # 1.5 (F3-R01): as mudanças de situação que não são a principal ficam no menu "…"
    pg.get_by_role('button', name='Mais ações').click()
    pg.get_by_role('menuitem', name='Pausar').click()
    pg.get_by_role('dialog').locator('textarea').fill('Cliente sem acesso à caldeira até dia 10')
    pg.get_by_role('dialog').get_by_role('button', name='Confirmar').click()
    pg.get_by_text('Cliente sem acesso à caldeira até dia 10').wait_for()
    pg.screenshot(path=F + 'prj-5-resumo.png', full_page=True)
    pg.goto(ERP + f'#/contratos/{ct}')
    # 1.5 (F3-R10): o projeto aparece no caminho do alto da ficha
    pg.locator(f'nav[aria-label=Caminho] a[href="#/projetos/{pid}"]').wait_for()
    pg.goto(ERP + '#/projetos')
    pg.get_by_text('Inspeção da caldeira 2').wait_for()
    pg.screenshot(path=F + 'prj-6-lista.png')
    pg.goto(ERP + '#/')
    # 1.4: o Hoje mostra as etapas do projeto em "Precisa de você"
    pg.get_by_text('Precisa de você').first.wait_for()
    pg.get_by_text('Etapa', exact=False).first.wait_for()
    pg.screenshot(path=F + 'prj-7-inicio.png', full_page=True)
    r = api(pg, 'resultado_projeto', {'id': pid})
    assert (r['contratado'], r['despesas'], r['resultado']) == ('3000.00', '350.00', '2650.00'), r
    print('situação, contrato com o link, lista, Início; resultado', r['resultado'], 'margem', r['margem'])


with sync_playwright() as p:
    b = p.chromium.launch()
    pg = b.new_page(viewport={'width': 1366, 'height': 900})
    pg.on('pageerror', lambda e: erros.append(pg.url + ' ' + str(e)))
    pg.goto(ERP); pg.wait_for_timeout(3000)
    cliente, orc = preparar(pg)
    pid = novo_projeto(pg, cliente)
    cronograma(pg, pid)
    ct = ligar_e_contrato(pg, pid, orc)
    documentos_financeiro(pg)
    situacao_e_telas(pg, pid, ct)
    print('erros de página:', erros)
    b.close()
    sys.exit(1 if erros else 0)
