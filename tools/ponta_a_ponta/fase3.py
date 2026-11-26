# Ponta a ponta da fase 3 do acabamento (ERP 1.5 + Financeiro 1.4, docs/acabamento/fase-3.md). Cada bloco
# confere um requisito na tela, com dados fictícios, e leva o código dele ([F3-R01] … [F3-R12]) para o
# `tools/rastreio.py` achar. Sobe só o ERP com o complemento: `zerar.sh` ou `so-erp.sh` antes.
# Fotos em /tmp/claude-0/e2e8/f3-*.png.
#
# O que prepara pela API (para a tela ter o que mostrar): um cliente com CNPJ e telefone, quatro
# orçamentos (rascunho, enviado, aceito → contrato em rascunho, aceito → contrato ativo) e duas OS
# (aberta e concluída). O projeto nasce pela tela, no "Novo projeto" do cabeçalho do cliente.
import json, datetime, re, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
hoje = datetime.date.today()
CNPJ = '11222333000181'
erros = []


def api(pg, cmd, args):
    """Chama um comando do ERP pelo servidor local (o mesmo caminho da tela)."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def orcamento(pg, cliente, titulo, recorrente=False):
    """Um orçamento em rascunho com um item (recorrente: o contrato dele sai mensal)."""
    o = api(pg, 'orcamento_novo', {})
    o.update({'parceiro_id': cliente, 'titulo': titulo})
    o['opcoes'][0]['itens'] = [{'descricao': titulo, 'quantidade': '1', 'preco_unitario': '2000', 'recorrente': recorrente}]
    return api(pg, 'orcamento_salvar', {'dados': o})['id']


def contrato(pg, orc, ativar):
    """Aceita o orçamento e faz o contrato dele (em rascunho ou ativo)."""
    api(pg, 'orcamento_enviar', {'id': orc})
    api(pg, 'orcamento_aceitar', {'id': orc, 'aceite': {'opcao': 0, 'por': 'Ana Exemplo'}})
    ct = api(pg, 'contrato_salvar', {'dados': api(pg, 'contrato_do_orcamento', {'orcamento_id': orc})})['id']
    if ativar:
        api(pg, 'contrato_ativar', {'id': ct})
    return ct


def ordem(pg, cliente, titulo, relato=None):
    """Uma OS aberta do cliente (com o relato, quando vai ser concluída)."""
    d = api(pg, 'os_nova', {})
    d.update({'parceiro_id': cliente, 'titulo': titulo, 'relato': relato})
    return api(pg, 'os_salvar', {'dados': d})['id']


def preparar(pg):
    st = api(pg, 'complemento_status', {})
    # a versão do Financeiro é a do Cargo.toml dele (era fixa em 1.4.0 e envelheceu na fase 7)
    vfin = re.search(r'^version = "([^"]+)"', open('erp/complementos/financeiro/Cargo.toml').read(), re.M).group(1)
    assert st['ligado'] and st['versao'] == vfin, st
    api(pg, 'empresa_salvar', {'dados': {'razao_social': 'Engenharia Exemplo Ltda'}})
    c = api(pg, 'parceiro_salvar', {'dados': {'nome': 'Condomínio Exemplo', 'cliente': True, 'tipo_pessoa': 'pj', 'documento': CNPJ,
                                              'telefone': '(32) 99999-0000', 'cidade': 'Juiz de Fora', 'uf': 'MG',
                                              'email': 'contato@exemplo.com.br'}})['id']
    ids = {'cliente': c, 'rascunho': orcamento(pg, c, 'Laudo NR-13 da caldeira 1'), 'enviado': orcamento(pg, c, 'PMOC do bloco A')}
    api(pg, 'orcamento_enviar', {'id': ids['enviado']})
    ids['ct_rascunho'] = contrato(pg, orcamento(pg, c, 'Inspeção de vasos'), False)
    ids['ct_ativo'] = contrato(pg, orcamento(pg, c, 'Manutenção mensal', True), True)
    ids['os_aberta'] = ordem(pg, c, 'Vistoria da casa de máquinas')
    ids['os_feita'] = ordem(pg, c, 'Troca de válvula', 'Válvula trocada e testada.')
    api(pg, 'os_concluir', {'id': ids['os_feita'], 'conclusao': {'recebido_por': 'Ana Exemplo'}})
    return ids


# ---------------------------------------------------------------- ajudas da tela
def cabecalho(pg):
    return pg.locator('header[data-ficha-cabecalho]')


def principal(pg):
    """O rótulo da ação principal do cabeçalho."""
    return cabecalho(pg).locator('button.btn-primario').inner_text().strip()


def menu(pg):
    """Abre o menu "…" e devolve os rótulos; fecha com Escape."""
    cabecalho(pg).get_by_role('button', name='Mais ações').click()
    itens = [x.strip() for x in pg.get_by_role('menuitem').all_inner_texts()]
    pg.keyboard.press('Escape')
    return itens


def etapa_atual(pg):
    """O rótulo da etapa em destaque na barra (sem o "›" que separa as etapas)."""
    return pg.locator('ol[aria-label=Etapas] li[aria-current=step] > span').first.inner_text().replace('✓', '').strip()


def abas_da_tela(pg):
    """Os rótulos das abas, sem a contagem que algumas levam ("Projetos 2")."""
    return [re.sub(r'\s*\d+$', '', t.split('\n')[0].strip()) for t in pg.get_by_role('tab').all_inner_texts()]


def campos_ligados(pg):
    """Quantos campos da ficha aceitam texto ou escolha (inclui os itens, fora dos fieldsets)."""
    return pg.locator('main :is(input, textarea, select):visible:enabled').count()


def com_borda(pg):
    """Quantos campos desligados ainda têm cara de campo (borda visível): a ficha só de leitura quer 0."""
    return pg.evaluate("""() => [...document.querySelectorAll('main .input:disabled')]
        .filter((e) => e.offsetParent && getComputedStyle(e).borderTopColor !== 'rgba(0, 0, 0, 0)').length""")


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


# ---------------------------------------------------------------- os requisitos
def cliente(pg, ids):
    """[F3-R04] a ficha abre no Resumo; [F3-R01] cabeçalho; [F3-R03] histórico."""
    pg.goto(ERP + f'#/clientes/{ids["cliente"]}')
    pg.locator('[data-historico] li').first.wait_for()
    cab = cabecalho(pg)
    conferir(pg.get_by_role('tab', selected=True).inner_text().startswith('Resumo'), '[F3-R04] a ficha não abriu no Resumo')
    conferir('11.222.333/0001-81' in cab.inner_text() and 'Juiz de Fora' in cab.inner_text(), '[F3-R04] cabeçalho sem CNPJ ou cidade')
    conferir(cab.get_by_role('link', name='WhatsApp').get_attribute('href').startswith('https://wa.me/55'), '[F3-R04] sem link de WhatsApp')
    conferir(principal(pg) == 'Novo projeto', '[F3-R04] a ação principal não é Novo projeto')
    # desde a fase 6 (F6-R04) "Novo orçamento" é um botão que abre a janela curta com o cliente travado
    conferir(cab.get_by_role('button', name='Novo orçamento').count() == 1, '[F3-R04] sem Novo orçamento ao lado')
    conferir(pg.locator('[data-numeros] > *').count() == 3, '[F3-R04] não são três números')
    abas = abas_da_tela(pg)
    conferir(abas == ['Resumo', 'Projetos', 'Orçamentos e contratos', 'OS', 'Documentos', 'Contatos', 'Dados'], f'[F3-R04] abas {abas}')
    conferir(cab.locator('nav[aria-label=Caminho] a[href="#/clientes"]').count() == 1, '[F3-R01] sem caminho')
    conferir('Arquivar o cadastro' in menu(pg), '[F3-R01] o menu de ações não tem Arquivar')
    conferir('criado' in pg.locator('[data-historico]').inner_text().lower(), '[F3-R03] o histórico não mostra "criado"')
    pg.screenshot(path=F + 'f3-1-cliente.png', full_page=True)
    pg.get_by_role('tab', name='Dados').click()
    conferir(pg.locator('span.rotulo', has_text='Razão social').count() == 1, '[F3-R04] a aba Dados não tem o formulário')
    print('cliente: Resumo, cabeçalho, números, abas, histórico e Dados')


def repetido(pg, ids):
    """[F3-R05] o cadastro novo avisa do CNPJ repetido e não impede salvar."""
    # desde a fase 6 (F6-R04) o cadastro novo é a janela curta; o endereço antigo ainda a abre
    pg.goto(ERP + '#/clientes/novo')
    dlg = pg.get_by_role('dialog')
    campo = dlg.locator('div:has(> span.rotulo:text-is("CNPJ")) input.input').first
    campo.fill(CNPJ)
    campo.blur()
    aviso = dlg.locator('[data-parecidos]')
    aviso.wait_for()
    conferir('Condomínio Exemplo' in aviso.inner_text(), '[F3-R05] o aviso não mostra o cliente que já existe')
    conferir(aviso.get_by_role('link', name='Abrir o que já existe').get_attribute('href') == f'#/clientes/{ids["cliente"]}', '[F3-R05] o botão não abre o que já existe')
    conferir(dlg.get_by_role('button', name='Criar o cadastro').is_enabled(), '[F3-R05] o aviso impediu salvar')
    pg.screenshot(path=F + 'f3-2-repetido.png', full_page=True)
    print('aviso de repetido com o link para o que já existe')


def projeto(pg, ids):
    """[F3-R06] o Resumo do projeto só lê; os campos ficam na aba Dados."""
    pg.goto(ERP + f'#/clientes/{ids["cliente"]}')
    pg.locator('[data-historico]').wait_for()
    cabecalho(pg).get_by_role('button', name='Novo projeto').click()
    dlg = pg.get_by_role('dialog')
    dlg.locator('input[placeholder^="Ex.: Inspeção"]').fill('Adequação NR-13 do bloco A')
    dlg.locator('input[type=date]').nth(1).fill((hoje + datetime.timedelta(days=30)).isoformat())
    dlg.get_by_role('button', name='Criar o projeto').click()
    pg.wait_for_url('**#/projetos/*')
    pid = int(pg.url.rsplit('/', 1)[1])
    pg.locator('[data-proximas]').wait_for()
    for parte in ('[data-proximas]', '[data-resultado]', '[data-falta]', '[data-historico]'):
        conferir(pg.locator(parte).count() == 1, f'[F3-R06] o Resumo não tem {parte}')
    conferir(pg.locator('main .input:visible').count() == 0, '[F3-R06] o Resumo tem campo para editar')
    conferir(pg.locator('ol[aria-label=Etapas]').count() == 1, '[F3-R02] o projeto não tem a barra de etapas')
    pg.screenshot(path=F + 'f3-3-projeto.png', full_page=True)
    pg.get_by_role('tab', name='Dados').click()
    conferir(pg.locator('main .input:visible').count() > 0, '[F3-R06] a aba Dados não tem os campos')
    print('projeto', pid, 'Resumo só de leitura, campos na aba Dados')
    return pid


def orcamentos(pg, ids, pid):
    """[F3-R07] rascunho edita, enviado lê; [F3-R10] o caminho e o "Ligar a um projeto" no menu."""
    pg.goto(ERP + f'#/orcamentos/{ids["rascunho"]}')
    pg.locator('ol[aria-label=Etapas]').wait_for()
    conferir(etapa_atual(pg) == 'Rascunho', '[F3-R07] a etapa atual não é Rascunho')
    conferir(campos_ligados(pg) > 0, '[F3-R07] o rascunho não abre para editar')
    conferir(principal(pg) == 'Enviar', f'[F3-R07] principal do rascunho: {principal(pg)}')
    conferir(pg.get_by_text('ligar a um projeto', exact=False).count() == 0, '[F3-R10] ainda há a linha "ligar a um projeto"')
    conferir('Ligar a um projeto' in menu(pg), '[F3-R10] o menu não tem Ligar a um projeto')
    # liga pela tela: o caminho passa a mostrar o projeto e o menu troca para "Mover para outro projeto"
    cabecalho(pg).get_by_role('button', name='Mais ações').click()
    pg.get_by_role('menuitem', name='Ligar a um projeto').click()
    dlg = pg.get_by_role('dialog')
    dlg.get_by_label('Projeto').select_option(str(pid))
    dlg.get_by_role('button', name='Ligar').click()
    caminho = cabecalho(pg).locator('nav[aria-label=Caminho]')
    caminho.locator(f'a[href="#/projetos/{pid}"]').wait_for()
    conferir(caminho.locator(f'a[href="#/clientes/{ids["cliente"]}"]').count() == 1, '[F3-R10] o caminho não tem o cliente')
    conferir('Mover para outro projeto' in menu(pg), '[F3-R10] o menu não tem Mover para outro projeto')
    pg.screenshot(path=F + 'f3-4-orcamento-rascunho.png', full_page=True)

    pg.goto(ERP + f'#/orcamentos/{ids["enviado"]}')
    pg.locator('ol[aria-label=Etapas]').wait_for()
    conferir(etapa_atual(pg) == 'Enviado', '[F3-R07] a etapa atual não é Enviado')
    conferir(campos_ligados(pg) == 0, '[F3-R07] o enviado abre para editar')
    conferir(com_borda(pg) == 0, '[F3-R07] campo só de leitura ainda com borda')
    conferir(principal(pg) == 'Registrar a resposta', f'[F3-R07] principal do enviado: {principal(pg)}')
    conferir('Nova revisão' in menu(pg), '[F3-R07] o menu não tem Nova revisão')
    pg.screenshot(path=F + 'f3-5-orcamento-enviado.png', full_page=True)
    print('orçamento: rascunho edita, enviado lê; ligado ao projeto pelo menu, caminho com cliente e projeto')


def contratos(pg, ids):
    """[F3-R08] contrato em rascunho edita e ativa; o ativo lê e faz aditivo."""
    pg.goto(ERP + f'#/contratos/{ids["ct_rascunho"]}')
    pg.locator('ol[aria-label=Etapas]').wait_for()
    conferir(etapa_atual(pg) == 'Rascunho', '[F3-R08] a etapa atual não é Rascunho')
    conferir(campos_ligados(pg) > 0, '[F3-R08] o rascunho não abre para editar')
    conferir(principal(pg) == 'Ativar', f'[F3-R08] principal do rascunho: {principal(pg)}')
    pg.goto(ERP + f'#/contratos/{ids["ct_ativo"]}')
    pg.locator('ol[aria-label=Etapas]').wait_for()
    pg.wait_for_timeout(400)
    conferir(etapa_atual(pg) == 'Ativo', '[F3-R08] a etapa atual não é Ativo')
    conferir(campos_ligados(pg) == 0, '[F3-R08] o ativo abre para editar')
    conferir(com_borda(pg) == 0, '[F3-R08] campo só de leitura ainda com borda')
    conferir(principal(pg) == 'Fazer aditivo', f'[F3-R08] principal do ativo: {principal(pg)}')
    conferir('Mover para outro projeto' in menu(pg) or 'Ligar a um projeto' in menu(pg), '[F3-R10] o contrato não tem a escolha do projeto no menu')
    pg.screenshot(path=F + 'f3-6-contrato-ativo.png', full_page=True)
    print('contrato: rascunho edita e ativa; ativo lê e faz aditivo')


def ordens(pg, ids):
    """[F3-R09] a OS aberta mostra o checklist e as fotos antes dos dados; a concluída lê."""
    pg.goto(ERP + f'#/os/{ids["os_aberta"]}')
    pg.locator('ol[aria-label=Etapas]').wait_for()
    conferir(etapa_atual(pg) == 'Aberta', '[F3-R09] a etapa atual não é Aberta')
    conferir(principal(pg) == 'Iniciar', f'[F3-R09] principal da OS aberta: {principal(pg)}')
    y = lambda sel: pg.locator(sel).first.bounding_box()['y']
    checklist = y('main .card-titulo:text-is("Checklist")')
    fotos = y('main .card-titulo:text-is("Fotos")')
    dados = y('main div:has(> span.rotulo:text-is("Cliente"))')
    conferir(checklist < dados and fotos < dados, '[F3-R09] o checklist e as fotos não vêm antes dos dados')
    conferir(campos_ligados(pg) > 0, '[F3-R09] a OS aberta não abre para editar')
    pg.screenshot(path=F + 'f3-7-os-aberta.png', full_page=True)
    pg.goto(ERP + f'#/os/{ids["os_feita"]}')
    pg.locator('ol[aria-label=Etapas]').wait_for()
    pg.wait_for_timeout(400)
    conferir(etapa_atual(pg) == 'Concluída', '[F3-R09] a etapa atual não é Concluída')
    conferir(campos_ligados(pg) == 0, '[F3-R09] a OS concluída abre para editar')
    conferir(com_borda(pg) == 0, '[F3-R09] campo só de leitura ainda com borda')
    print('OS: campo primeiro na aberta; concluída só lê')


def financeiro(pg):
    """[F3-R11] seis abas; [F3-R12] contas e plano de contas na engrenagem."""
    pg.goto(ERP + '#/financeiro')
    pg.get_by_role('tab', name='Conciliação').wait_for()
    abas = abas_da_tela(pg)
    conferir(abas == ['Resumo', 'A receber', 'A pagar', 'Conciliação', 'Cobrança', 'Relatórios'], f'[F3-R11] abas {abas}')
    pg.get_by_role('tab', name='A pagar').click()
    sub = [t.split('\n')[0].strip() for t in pg.get_by_role('tab').all_inner_texts()]
    conferir('Contas a pagar' in ' '.join(sub) and 'Despesas fixas' in ' '.join(sub), f'[F3-R11] sub-abas de A pagar {sub}')
    pg.get_by_role('tab', name='Relatórios').click()
    sub = ' '.join(pg.get_by_role('tab').all_inner_texts())
    conferir('Impostos' in sub and 'DRE' in sub and 'Contador' in sub, f'[F3-R11] sub-abas de Relatórios {sub}')
    conferir('Contas' not in abas and 'Plano de contas' not in abas, '[F3-R12] contas ainda nas abas do Financeiro')

    pg.goto(ERP + '#/config')
    item = pg.get_by_role('navigation', name='Configurações').get_by_role('link', name='Contas e plano de contas')
    item.click()
    pg.get_by_role('tab', name='Contas e caixa').wait_for()
    abas = abas_da_tela(pg)
    conferir(abas == ['Contas e caixa', 'Plano de contas'], f'[F3-R12] abas da engrenagem {abas}')
    conferir(pg.get_by_role('button', name='Nova conta').count() == 1, '[F3-R12] sem Nova conta na engrenagem')
    pg.screenshot(path=F + 'f3-8-config-financeiro.png', full_page=True)
    print('Financeiro: seis abas; contas e plano em Configurações → Financeiro')


def main():
    with sync_playwright() as p:
        nav = p.chromium.launch()
        pg = nav.new_page(viewport={'width': 1366, 'height': 900})
        falhas = []
        pg.on('pageerror', lambda e: falhas.append(str(e)))
        pg.goto(ERP)
        pg.wait_for_load_state('networkidle')
        ids = preparar(pg)
        cliente(pg, ids)
        repetido(pg, ids)
        pid = projeto(pg, ids)
        orcamentos(pg, ids, pid)
        contratos(pg, ids)
        ordens(pg, ids)
        financeiro(pg)
        nav.close()
    erros.extend(f'erro na página: {f}' for f in falhas)
    if erros:
        print('\nFALHAS:', *erros, sep='\n  ')
        sys.exit(1)
    print('\nfase 3: tudo conferido [F3-R01] [F3-R02] [F3-R03] [F3-R04] [F3-R05] [F3-R06] [F3-R07] [F3-R08] [F3-R09] [F3-R10] [F3-R11] [F3-R12]')


if __name__ == '__main__':
    main()
