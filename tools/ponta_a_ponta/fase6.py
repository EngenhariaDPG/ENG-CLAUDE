# Ponta a ponta da fase 6 do acabamento (docs/acabamento/fase-6.md): criar numa janela curta [F6-R04].
# Para o cliente, o projeto, o orçamento, o contrato e a OS: o botão da lista abre a janela do kit
# (FormModal) só com os campos mínimos; ao criar, abre a ficha da coisa nova. Também confere que o
# endereço antigo (#/orcamentos/novo) abre a mesma janela e que, de dentro do projeto, o cliente vem
# travado e a coisa nova fica ligada ao projeto. Dados fictícios.
#
# As outras regras da fase (molde de lista, tamanhos, cores, ação principal, claro e escuro) são
# conferidas pela revisão automática das telas: `revisao.py erp` e `revisao.py crm`.
#
# Como rodar: o ERP zerado (ou com os dados das outras fases; os nomes daqui são próprios):
#   bash tools/ponta_a_ponta/zerar.sh && python3 tools/ponta_a_ponta/fase6.py
import datetime, json, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
# a janela curta: no máximo estes campos (o contrato recorrente é o maior: 7)
MAXIMO_DE_CAMPOS = 7
hoje = datetime.date.today()
erros = []


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def api(pg, cmd, args):
    """Chama um comando do ERP (o mesmo caminho da tela)."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def janela(pg, nome):
    """A janela de criar aberta, já conferida: é o FormModal do kit e tem só os campos mínimos."""
    dlg = pg.get_by_role('dialog')
    dlg.wait_for()
    conferir(dlg.locator('form').count() == 1, f'[F6-R04] {nome}: a janela não é o formulário do kit')
    campos = dlg.locator(':is(input, select, textarea):visible').count()
    conferir(0 < campos <= MAXIMO_DE_CAMPOS, f'[F6-R04] {nome}: {campos} campos na janela (máximo {MAXIMO_DE_CAMPOS})')
    return dlg


def criou(pg, caminho, nome):
    """Depois de criar, a ficha da coisa nova está aberta; devolve o id dela."""
    pg.wait_for_url(f'**#/{caminho}/*')
    pg.wait_for_timeout(600)
    ident = pg.url.rsplit('/', 1)[1]
    conferir(ident.isdigit(), f'[F6-R04] {nome}: não abriu a ficha ({pg.url})')
    conferir(pg.get_by_role('dialog').count() == 0, f'[F6-R04] {nome}: a janela ficou aberta')
    return int(ident) if ident.isdigit() else 0


def pela_lista(pg, lista, botao):
    """Abre a lista e clica na ação principal dela."""
    pg.goto(ERP + '#' + lista)
    pg.locator('[data-molde-lista] [data-acoes] .btn-primario', has_text=botao).click()


def cliente(pg):
    """[F6-R04] cliente: tipo, documento, nome e papel; abre a ficha do cliente."""
    pela_lista(pg, '/clientes', 'Novo')
    dlg = janela(pg, 'cliente')
    dlg.locator('div:has(> span.rotulo:has-text("Razão social")) input').fill('Laticínio Exemplo da Fase 6')
    dlg.get_by_role('button', name='Criar o cadastro').click()
    cid = criou(pg, 'clientes', 'cliente')
    pg.screenshot(path=F + 'f6-1-cliente-criado.png')
    print('cliente', cid, 'criado na janela curta; a ficha abriu')
    return cid


def escolher_cliente(dlg, cid):
    dlg.locator('div:has(> span.rotulo:has-text("Cliente")) select').select_option(str(cid))


def titulo(dlg, texto):
    dlg.locator('div:has(> span.rotulo:has-text("Título")) input').fill(texto)


def projeto(pg, cid):
    """[F6-R04] projeto: cliente, título, começo e entrega; abre o projeto."""
    pela_lista(pg, '/projetos', 'Novo projeto')
    dlg = janela(pg, 'projeto')
    escolher_cliente(dlg, cid)
    titulo(dlg, 'Adequação da caldeira da fase 6')
    dlg.get_by_role('button', name='Criar o projeto').click()
    pid = criou(pg, 'projetos', 'projeto')
    print('projeto', pid, 'criado na janela curta')
    return pid


def orcamento(pg, cid):
    """[F6-R04] orçamento: só cliente e título; abre a ficha, onde se montam as opções."""
    pela_lista(pg, '/orcamentos', 'Novo orçamento')
    dlg = janela(pg, 'orçamento')
    conferir(dlg.locator(':is(input, select):visible').count() == 2, '[F6-R04] orçamento: a janela pede mais que cliente e título')
    escolher_cliente(dlg, cid)
    titulo(dlg, 'Inspeção NR-13 da fase 6')
    pg.screenshot(path=F + 'f6-2-novo-orcamento.png')
    dlg.get_by_role('button', name='Criar o orçamento').click()
    oid = criou(pg, 'orcamentos', 'orçamento')
    print('orçamento', oid, 'criado na janela curta')
    return oid


def contrato(pg, cid):
    """[F6-R04] contrato recorrente: o mínimo do rascunho (início, fim, período e valor)."""
    pela_lista(pg, '/contratos', 'Novo contrato')
    dlg = janela(pg, 'contrato')
    escolher_cliente(dlg, cid)
    titulo(dlg, 'PMOC da fase 6')
    dlg.locator('div:has(> span.rotulo:has-text("Valor de cada período")) input').fill('900')
    dlg.get_by_role('button', name='Criar o contrato').click()
    kid = criou(pg, 'contratos', 'contrato')
    print('contrato', kid, 'criado na janela curta')
    return kid


def os_nova(pg, cid):
    """[F6-R04] OS: cliente, título e quando; abre a ficha da OS."""
    pela_lista(pg, '/os', 'Nova OS')
    dlg = janela(pg, 'OS')
    escolher_cliente(dlg, cid)
    titulo(dlg, 'Visita da fase 6')
    dlg.get_by_role('button', name='Criar a OS').click()
    sid = criou(pg, 'os', 'OS')
    print('OS', sid, 'criada na janela curta')
    return sid


def endereco_antigo(pg):
    """[F6-R04] o endereço antigo de criar abre a mesma janela, sobre a lista."""
    pg.goto(ERP + '#/orcamentos')
    pg.locator('[data-molde-lista]').wait_for()
    pg.goto(ERP + '#/orcamentos/novo')
    dlg = pg.get_by_role('dialog')
    dlg.wait_for()
    conferir(dlg.get_by_role('button', name='Criar o orçamento').count() == 1, '[F6-R04] #/orcamentos/novo não abriu a janela de criar')
    conferir(pg.url.endswith('#/orcamentos'), f'[F6-R04] o endereço não voltou para a lista ({pg.url})')
    # a janela é da tela onde abriu: mudar de tela fecha
    pg.goto(ERP + '#/clientes')
    pg.wait_for_timeout(500)
    conferir(pg.get_by_role('dialog').count() == 0, '[F6-R04] a janela de criar ficou aberta em outra tela')
    print('o endereço antigo abre a janela curta sobre a lista; mudar de tela fecha')


def do_projeto(pg, pid, cid):
    """[F6-R04] de dentro do projeto: o cliente vem travado e o orçamento fica ligado ao projeto."""
    pg.goto(ERP + f'#/projetos/{pid}')
    pg.get_by_role('tab', name='Orçamentos, contratos e OS').click()
    pg.get_by_role('button', name='Novo orçamento').click()
    dlg = janela(pg, 'orçamento do projeto')
    sel = dlg.locator('div:has(> span.rotulo:has-text("Cliente")) select')
    pg.wait_for_function('(id) => document.querySelector("[role=dialog] select")?.value === String(id)', arg=cid)
    conferir(sel.is_disabled(), '[F6-R04] o cliente do projeto não veio travado')
    dlg.get_by_role('button', name='Criar o orçamento').click()
    oid = criou(pg, 'orcamentos', 'orçamento do projeto')
    ligado = api(pg, 'projeto_de', {'tipo': 'orcamento', 'id': oid})
    conferir(bool(ligado) and ligado.get('id') == pid, f'[F6-R04] o orçamento não ficou ligado ao projeto ({ligado})')
    print('de dentro do projeto: cliente travado e orçamento ligado')


def main():
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page(viewport={'width': 1366, 'height': 768})
        pg.goto(ERP)
        pg.wait_for_timeout(1500)
        cid = cliente(pg)
        pid = projeto(pg, cid)
        orcamento(pg, cid)
        contrato(pg, cid)
        os_nova(pg, cid)
        endereco_antigo(pg)
        do_projeto(pg, pid, cid)
        b.close()
    if erros:
        print('FALHAS:', *erros, sep='\n  ')
        sys.exit(1)
    print('fase 6: tudo conferido [F6-R04]')


if __name__ == '__main__':
    main()
