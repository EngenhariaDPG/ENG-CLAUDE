# Revisão dos formulários em janela (modais) em 1366 e 1920: abre cada um e procura texto cortado,
# quebrado ou rolagem de lado (a mesma checagem da revisao.py).
# Os dados vêm do fase3.py (rode antes, no ERP zerado): orçamento 1 em rascunho, contrato 2 ativo, OS 1 aberta.
import re
from playwright.sync_api import sync_playwright
PROBLEMAS = re.search(r'PROBLEMAS = r"""(.*?)"""', open(__file__.replace('modais.py', 'revisao.py')).read(), re.S).group(1)
ERP = 'http://127.0.0.1:8799/#'
CASOS = [('/financeiro', [('tab', 'A pagar'), ('button', 'Nova conta a pagar')]),
         ('/orcamentos/1', [('button', 'Sugerir pelo pedido…')]),
         ('/orcamentos/{rascunho}', [('button', 'Enviar')]),  # "Enviar" envia: um rascunho novo a cada largura
         # 1.5 (F3-R08/R09): a ação principal no cabeçalho, o resto no menu "Mais ações"
         ('/contratos/2', [('button', 'Fazer aditivo')]),
         ('/contratos/2', [('button', 'Mais ações'), ('menuitem', 'Reajuste')]),
         ('/contratos/2', [('button', 'Mais ações'), ('menuitem', 'Renovar')]),
         ('/os/1', [('button', 'Mais ações'), ('menuitem', 'Concluir')]),
         ('/os/1', [('button', 'Relatório')]),
         ('/catalogo', [('button', 'Começar de um modelo')])]


def rascunho(pg):
    """Um orçamento novo em rascunho do cliente 1 (o "Enviar" da ficha manda de verdade)."""
    return pg.evaluate("""async () => {
        const c = (n, a) => fetch('/api/' + n, {method: 'POST', headers: {'content-type': 'application/json'},
            body: JSON.stringify(a)}).then((r) => r.json());
        const o = await c('orcamento_novo', {});
        o.parceiro_id = 1; o.titulo = 'Visita técnica';
        o.opcoes[0].itens = [{descricao: 'Visita técnica', quantidade: '1', preco_unitario: '500'}];
        return (await c('orcamento_salvar', {dados: o})).id; }""")


with sync_playwright() as p:
    b = p.chromium.launch(); pg = b.new_page()
    for w, h in [(1366, 768), (1920, 1080)]:
        pg.set_viewport_size({'width': w, 'height': h})
        for rota, passos in CASOS:
            if '{rascunho}' in rota:
                rota = rota.format(rascunho=rascunho(pg))
            pg.goto(ERP + rota); pg.reload(); pg.wait_for_timeout(1800)
            try:
                for papel, nome in passos:
                    pg.get_by_role(papel, name=nome, exact=False).first.click(timeout=5000); pg.wait_for_timeout(900)
            except Exception as e:
                print(w, rota, passos[-1][1], 'não abriu:', str(e).splitlines()[0][:80]); continue
            a = [x for x in pg.evaluate(PROBLEMAS) if 'R$' not in x[2]]
            nome = passos[-1][1].replace(' ', '_').replace('…', '')
            pg.screenshot(path=f'/tmp/claude-0/e2e9/revisao/modal-{w}-{nome}.png')
            print(w, rota, passos[-1][1], sorted({tuple(x) for x in a}) or 'ok')
    b.close()
