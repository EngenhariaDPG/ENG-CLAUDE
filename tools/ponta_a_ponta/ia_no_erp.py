# Ponta a ponta do ERP 0.8 + Financeiro 1.2 (dados fictícios, IA falsa na porta 8797): o Prumo no ERP,
# Sugerir pelo pedido e a apresentação no orçamento, o resumo do contrato, o relato da OS e a leitura da
# nota (XML e PDF) no Financeiro. Usa o banco do ponta a ponta da 0.7 (e2e8).
import json
from playwright.sync_api import sync_playwright
ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e9/'
erros = []

def api(pg, cmd, args):
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None

def prumo(pg):
    pg.goto(ERP + '#/'); pg.wait_for_timeout(1500)
    pg.keyboard.press('Control+j')
    caixa = pg.locator('textarea').last
    caixa.fill('como estão as OS?'); caixa.press('Enter')
    pg.get_by_text('Não há OS atrasadas.').wait_for(timeout=20000)
    pg.screenshot(path=F + '1-prumo.png')
    pg.keyboard.press('Control+j')
    print('Prumo: consultou o resumo das OS e respondeu')

def orcamento(pg):
    d = api(pg, 'orcamento_novo', {})
    d['parceiro_id'] = api(pg, 'parceiro_listar', {})[0]['id']
    d['titulo'] = 'PMOC do bloco C'
    d['prazo_execucao'] = '10 dias úteis'
    o = api(pg, 'orcamento_salvar', {'dados': d})
    pg.goto(ERP + f"#/orcamentos/{o['id']}"); pg.wait_for_timeout(1500)
    pg.get_by_role('button', name='Sugerir pelo pedido…').click()
    pg.get_by_placeholder('Preciso do PMOC dos 12 aparelhos do bloco A', exact=False).fill('Preciso do PMOC dos 12 aparelhos do bloco C')
    pg.get_by_role('button', name='Sugerir', exact=True).click()
    pg.get_by_text('PMOC dos 12 aparelhos').wait_for(timeout=15000)
    pg.screenshot(path=F + '2-sugerir-itens.png')
    pg.get_by_role('button', name='Adicionar os marcados').click()
    pg.wait_for_timeout(800)
    pg.get_by_role('button', name='Salvar').first.click()
    pg.wait_for_timeout(1500)
    pg.get_by_role('button', name='Sugerir a apresentação').click()
    pg.get_by_role('button', name='Usar este texto').click()
    pg.get_by_role('button', name='Salvar').first.click()
    pg.wait_for_timeout(1500)
    v = api(pg, 'orcamento_ver', {'id': o['id']})
    itens = v['dados']['opcoes'][0]['itens']
    assert len(itens) == 1 and itens[0]['quantidade'] in ('12', '12.00') and 'PMOC' in itens[0]['descricao'].upper(), itens
    assert v['dados']['apresentacao'].startswith('Texto redigido pela IA'), v['dados']['apresentacao']
    pg.screenshot(path=F + '3-orcamento.png', full_page=True)
    print('Orçamento: item sugerido (12) e apresentação gravados pelo Salvar')

def contrato_e_os(pg):
    pg.goto(ERP + '#/contratos/1'); pg.wait_for_timeout(1500)
    pg.get_by_role('button', name='Resumir o contrato').click()
    pg.get_by_text('Texto redigido pela IA').first.wait_for(timeout=15000)
    pg.screenshot(path=F + '4-contrato-resumo.png')
    os_ = api(pg, 'os_listar', {})
    lista = os_ if isinstance(os_, list) else os_.get('itens', [])
    aberta = next(x for x in lista if x['status'] in ('aberta', 'em_execucao'))
    pg.goto(ERP + f"#/os/{aberta['id']}"); pg.wait_for_timeout(1500)
    pg.get_by_role('button', name='Sugerir o relato').click()
    pg.get_by_role('button', name='Usar este texto').click()
    valor = pg.evaluate("() => [...document.querySelectorAll('textarea')].some(t => t.value.startsWith('Texto redigido'))")
    assert valor, 'o relato sugerido foi para o campo'
    pg.screenshot(path=F + '5-os-relato.png', full_page=True)
    print('Contrato resumido; OS', aberta['codigo'], 'com o relato no campo:', valor)

def nota(pg, arquivo, espera):
    pg.goto(ERP + '#/financeiro'); pg.reload(); pg.wait_for_timeout(2500)
    pg.get_by_role('tab', name='A pagar', exact=True).click()
    pg.get_by_role('button', name='Nova conta a pagar').click()
    pg.locator('input[type=file]').set_input_files(F + arquivo)
    pg.get_by_text(espera, exact=False).first.wait_for(timeout=15000)
    pg.wait_for_timeout(500)
    campos = pg.evaluate("() => [...document.querySelectorAll('dialog input, [role=dialog] input')].map(i => i.value).filter(Boolean)")
    pg.screenshot(path=F + f'6-nota-{arquivo.split(".")[1]}.png')
    pg.keyboard.press('Escape')
    print('Nota', arquivo, '→', campos)
    return campos

with sync_playwright() as p:
    b = p.chromium.launch()
    pg = b.new_page(viewport={'width': 1600, 'height': 950})
    pg.on('pageerror', lambda e: erros.append(str(e)))
    pg.goto(ERP); pg.wait_for_timeout(3000)
    st = api(pg, 'complemento_status', {})
    assert st['ligado'] and st['versao'] == '1.2.0', st
    prumo(pg)
    orcamento(pg)
    contrato_e_os(pg)
    x = nota(pg, 'nfe-exemplo.xml', 'Lido da nota')
    assert 'Fornecedora Exemplo Ltda' in x and '1250.40' in x and '4521' in x, x
    p_ = nota(pg, 'nfse-exemplo.pdf', 'confira')
    assert '11222333000181' in p_ and '2835.00' in p_ and 'Manutenções Exemplo Ltda' in p_, p_
    print('erros de página:', erros)
    b.close()
