# Revisão automática das telas (ERP 0.9; nos dois programas desde a fase 6 do acabamento,
# docs/acabamento/fase-6.md). Passa por todas as telas em duas larguras (notebook 1366 e monitor 1920)
# e nos dois modos (claro e escuro) [F6-R05], abre cada grupo do menu e procura:
# - erro de página, erro no console, texto cortado (overflow sem reticências), texto quebrado em
#   controles de uma linha (botões, menus, cabeçalhos de tabela, etiquetas), rolagem de lado;
# - [F6-R06] tamanho de texto fora dos quatro (`t-pagina`, `t-cartao`, `t-texto`, `t-legenda`) [F6-R03],
#   cor de situação fora das cinco (`$lib/situacao`) [F6-R01] e mais de uma ação principal na tela;
# - [F6-R05] texto com pouco contraste (menos de 3:1 contra o fundo);
# - [F6-R02] nas telas de lista (LISTAS): o molde (`MoldeLista`), a explicação numa linha, a busca à
#   esquerda da ação principal, a contagem em cada aba e a linha da tabela que abre a ficha.
# Tira um print de cada tela para conferir de olho.
#
# Uso: python3 revisao.py [erp|crm] [claro|escuro|ambos]   (padrão: erp ambos)
import json, sys
from playwright.sync_api import sync_playwright
PROGRAMA = sys.argv[1] if len(sys.argv) > 1 else 'erp'
MODOS = ['claro', 'escuro'] if (sys.argv[2] if len(sys.argv) > 2 else 'ambos') == 'ambos' else [sys.argv[2]]
BASE = {'erp': 'http://127.0.0.1:8799/', 'crm': 'http://127.0.0.1:8788/'}[PROGRAMA]
CHAVE_TEMA = {'erp': 'eng-erp-tema', 'crm': 'eng-tema'}[PROGRAMA]
ERP = BASE
OUT = f'/tmp/claude-0/e2e9/revisao-{PROGRAMA}/'
import os; os.makedirs(OUT, exist_ok=True)

ROTAS_CRM = ['/', '/agenda', '/empresas', '/empresas/1', '/cadastros', '/funil', '/oportunidades/1', '/entradas', '/propostas',
             '/propostas/1', '/carteira', '/parceiros', '/campanhas', '/campanhas/nova', '/personas', '/licitacoes', '/obras-cno', '/radar',
             '/email', '/vendas', '/mapa', '/config', '/config/servicos', '/config/obrigacoes', '/config?secao=inicio', '/config?secao=primeira']
ROTAS_ERP = ['/', '/orcamentos', '/orcamentos/novo', '/orcamentos/1', '/contratos', '/contratos/novo', '/contratos/1',
         '/crm', '/os', '/os/nova', '/os/1', '/financeiro', '/clientes', '/clientes/novo', '/clientes/1',
         '/catalogo', '/catalogo/novo', '/catalogo/1', '/custo-hora', '/empresa', '/config', '/ajuda', '/documentos', '/documentos/1', '/projetos', '/projetos/1', '/mapa',
         '/projetos/mapa', '/config?secao=inicio', '/config?secao=ia', '/config?secao=backup', '/config?secao=primeira', '/custo-hora',
         # fase 8: equipamentos em obra (rodar depois do fase8.py, que cria o equipamento 1 e a obra 1)
         '/equipamentos', '/equipamentos/1', '/equipamentos/calendario', '/obras', '/obras/1', '/config?secao=inspecoes',
         # fase 11: os modelos de checklist (rodar depois do fase11.py, que cria o modelo 1)
         '/equipamentos/modelos', '/equipamentos/modelos/1', '/equipamentos/modelos/novo',
         # fase 12: o laudo da inspeção 1 (rodar depois do fase12.py)
         '/equipamentos/inspecoes/1/laudo']
ROTAS = ROTAS_ERP if PROGRAMA == 'erp' else ROTAS_CRM
# [F6-R02] as telas de lista de cada programa: têm de estar no molde
LISTAS = {
    'erp': {'/orcamentos', '/contratos', '/os', '/clientes', '/catalogo', '/documentos', '/projetos', '/custo-hora', '/equipamentos', '/obras',
            '/equipamentos/modelos'},
    'crm': {'/empresas', '/propostas', '/carteira', '/entradas', '/parceiros', '/campanhas', '/personas', '/licitacoes', '/obras-cno'},
}[PROGRAMA]

# [F6-R02] o que o molde de lista promete (vale para toda tela que usa o molde)
MOLDE = r"""() => {
  const achados = [];
  const m = document.querySelector('[data-molde-lista]');
  if (!m) return [['fora do molde de lista', '', '']];
  const exp = m.querySelector('[data-explicacao]');
  const lh = exp ? parseFloat(getComputedStyle(exp).lineHeight) : 0;
  if (!exp || !exp.innerText.trim()) achados.push(['lista sem explicação', '', '']);
  else if (exp.getBoundingClientRect().height > lh * 1.5) achados.push(['explicação em mais de uma linha', '', exp.innerText.slice(0, 60)]);
  const busca = m.querySelector('[data-busca]');
  const principal = m.querySelector('[data-acoes] .btn-primario');
  if (!busca) achados.push(['lista sem busca', '', '']);
  else if (principal && principal.getBoundingClientRect().left < busca.getBoundingClientRect().left) achados.push(['busca à direita da ação', '', '']);
  for (const t of m.querySelectorAll('[role=tab]')) {
    if (!/\d/.test(t.querySelector('span')?.innerText ?? '')) achados.push(['aba sem contagem', '', t.innerText.trim()]);
  }
  if (!m.hasAttribute('data-sem-ficha')) {
    for (const tr of m.querySelectorAll('[data-lista] tbody tr')) {
      if (!tr.classList.contains('clicavel')) { achados.push(['linha não abre a ficha', '', tr.innerText.slice(0, 40)]); break; }
    }
  }
  return achados;
}"""

PROBLEMAS = r"""() => {
  const achados = [];
  const visivel = (e) => { const r = e.getBoundingClientRect(); return r.width > 0 && r.height > 0; };
  const nome = (e) => (e.innerText || e.value || '').trim().replace(/\s+/g, ' ').slice(0, 60);
  // controles de uma linha que quebraram
  for (const e of document.querySelectorAll('button, .btn, a, th, .kbd, nav *, [role=menuitem], label > span, .badge')) {
    if (!visivel(e) || !nome(e) || e.children.length > 3) continue;
    const cs = getComputedStyle(e);
    const lh = parseFloat(cs.lineHeight) || parseFloat(cs.fontSize) * 1.3;
    if (cs.whiteSpace !== 'normal' || e.tagName === 'TH') {
      // nowrap: confere se corta
      if (e.scrollWidth > e.clientWidth + 2 && cs.overflow !== 'visible' && cs.textOverflow !== 'ellipsis')
        achados.push(['cortado', e.tagName, nome(e)]);
    }
    // (um botão em forma de cartão, como os números do mês, ou feito de linhas — um <div> com o nome e outro com a
    // descrição, como os modelos do catálogo — tem várias linhas de propósito)
    const deLinhas = e.classList.contains('card') || !!e.querySelector(':scope > div, :scope > p');
    if ((['BUTTON', 'TH'].includes(e.tagName) || e.classList.contains('btn') || e.getAttribute('role') === 'menuitem') && !deLinhas) {
      const h = e.getBoundingClientRect().height;
      const pad = parseFloat(cs.paddingTop) + parseFloat(cs.paddingBottom) + parseFloat(cs.borderTopWidth) + parseFloat(cs.borderBottomWidth);
      if (h - pad > lh * 1.7) achados.push(['quebrou', e.tagName, nome(e)]);
    }
  }
  // inputs de texto cortando o placeholder
  for (const e of document.querySelectorAll('input[placeholder]')) {
    if (!visivel(e)) continue;
    const c = document.createElement('canvas').getContext('2d');
    const cs = getComputedStyle(e); c.font = `${cs.fontSize} ${cs.fontFamily}`;
    if (c.measureText(e.placeholder).width > e.clientWidth - 16) achados.push(['placeholder cortado', 'INPUT', e.placeholder.slice(0, 60)]);
  }
  // select com a opção escolhida cortada
  for (const e of document.querySelectorAll('select')) {
    if (!visivel(e) || e.selectedIndex < 0) continue;
    const c = document.createElement('canvas').getContext('2d');
    const cs = getComputedStyle(e); c.font = `${cs.fontSize} ${cs.fontFamily}`;
    const t = e.options[e.selectedIndex].text;
    if (c.measureText(t).width > e.clientWidth - 34) achados.push(['select cortado', 'SELECT', t.slice(0, 60)]);
  }
  // [F6-R03] [F6-R06] tamanho de texto fora dos quatro (20, 14, 13 e 12 px); o mapa e os desenhos ficam de fora
  const TAMANHOS = new Set(['20px', '14px', '13px', '12px']);
  for (const e of document.querySelectorAll('body *')) {
    if (!visivel(e) || e.closest('svg, .leaflet-container, [data-sem-revisao]')) continue;
    const temTexto = [...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim());
    if (!temTexto) continue;
    const t = getComputedStyle(e).fontSize;
    if (!TAMANHOS.has(t)) achados.push(['tamanho fora', t, nome(e)]);
  }
  // [F6-R01] [F6-R06] cor de situação fora das cinco
  for (const e of document.querySelectorAll('[data-cor]')) {
    if (!['cinza', 'azul', 'amarelo', 'vermelho', 'verde'].includes(e.dataset.cor)) achados.push(['cor fora', e.dataset.cor, nome(e)]);
  }
  // [F6-R06] mais de uma ação principal na tela (as janelas abertas contam à parte)
  const principais = [...document.querySelectorAll('.btn-primario')].filter((e) => visivel(e) && !e.closest('[role=dialog]'));
  if (principais.length > 1) achados.push(['duas ações principais', String(principais.length), principais.map(nome).join(' | ')]);
  // [F6-R05] texto com pouco contraste (menos de 3:1 contra o fundo de verdade)
  const rgb = (c) => (c.match(/[\d.]+/g) || []).map(Number);
  const lum = ([r, g, b]) => { const f = (v) => { v /= 255; return v <= 0.03928 ? v / 12.92 : ((v + 0.055) / 1.055) ** 2.4; }; return 0.2126 * f(r) + 0.7152 * f(g) + 0.0722 * f(b); };
  const fundo = (e) => { for (let x = e; x; x = x.parentElement) { const c = rgb(getComputedStyle(x).backgroundColor); if (c.length >= 3 && (c[3] === undefined || c[3] > 0.5)) return c; } return [255, 255, 255]; };
  for (const e of document.querySelectorAll('body *')) {
    if (!visivel(e) || e.closest('svg, .leaflet-container, [data-sem-revisao], :disabled, [aria-disabled=true]')) continue;
    if (![...e.childNodes].some((n) => n.nodeType === 3 && n.textContent.trim())) continue;
    const cs = getComputedStyle(e);
    if (parseFloat(cs.opacity) < 1) continue;
    const a = lum(rgb(cs.color)), b = lum(fundo(e));
    const razao = (Math.max(a, b) + 0.05) / (Math.min(a, b) + 0.05);
    if (razao < 3) achados.push(['pouco contraste', razao.toFixed(1), nome(e)]);
  }
  // a página rola de lado?
  if (document.documentElement.scrollWidth > window.innerWidth + 2) achados.push(['rola de lado', 'HTML', String(document.documentElement.scrollWidth)]);
  return achados;
}"""

def revisar(pg, largura, altura, modo=''):
    """Revisa todas as telas numa largura; os prints levam o modo e a largura no nome."""
    pg.set_viewport_size({'width': largura, 'height': altura})
    todos = {}
    for r in ROTAS:
        erros = []
        pg.on('pageerror', lambda e, l=erros: l.append(str(e)))
        pg.goto(ERP + '#' + r); pg.wait_for_timeout(1800)
        # os cartões de número (rótulo, valor e nota em linhas) são de propósito: ficam de fora
        # (o filtro vale só para as conferências antigas de corte e quebra; as da fase 6 não têm exceção)
        antigas = ('quebrou', 'cortado')
        achados = [x for x in pg.evaluate(PROBLEMAS) if not (x[0] in antigas and ('R$' in x[2] and x[0] == 'quebrou' or x[2][:1].isupper() and x[2].split(' ')[0].isupper() and len(x[2].split(' ')[0]) > 3))]
        # [F6-R02] a tela de lista no molde (e toda tela que usa o molde, conferida do mesmo jeito)
        if r in LISTAS or pg.locator('[data-molde-lista]').count():
            achados += pg.evaluate(MOLDE)
        nome = (r.strip('/').replace('/', '_') or 'inicio')
        pg.screenshot(path=f'{OUT}{modo}-{largura}-{nome}.png', full_page=True)
        pg.evaluate("() => document.querySelector('[role=dialog]') && document.dispatchEvent(new KeyboardEvent('keydown', {key: 'Escape'}))")
        pg.remove_listener('pageerror', pg.listeners('pageerror')[-1]) if hasattr(pg, 'listeners') else None
        uniq = sorted({tuple(a) for a in achados})
        if uniq or erros:
            todos[r] = {'achados': uniq, 'erros': erros}
    # as abas do Financeiro (as telas do complemento)
    if PROGRAMA != 'erp':
        return todos
    pg.goto(ERP + '#/financeiro'); pg.wait_for_timeout(2000)
    for aba in ['A receber', 'A pagar', 'Conciliação', 'Cobrança', 'Impostos', 'DRE', 'Contador', 'Cadastros']:
        b = pg.get_by_role('tab', name=aba, exact=True)
        if not b.count(): continue
        b.first.click(); pg.wait_for_timeout(900)
        a = [x for x in pg.evaluate(PROBLEMAS) if 'R$' not in x[2]]
        if aba in ('A receber', 'A pagar'):  # [F6-R02] as listas do Financeiro, no molde embutido
            a += pg.evaluate(MOLDE)
        if a: todos[f'financeiro/{aba}'] = {'achados': sorted({tuple(x) for x in a}), 'erros': []}
        pg.screenshot(path=f'{OUT}{modo}-{largura}-fin-{aba}.png', full_page=True)
    # os grupos do menu abertos
    pg.goto(ERP + '#/'); pg.wait_for_timeout(1200)
    for g in ['Orçamentos e contratos']:  # 1.4: o único grupo com lista (o resto é link direto)
        b = pg.get_by_role('button', name=g)
        if b.count():
            b.first.click(); pg.wait_for_timeout(300)
            a = [x for x in pg.evaluate(PROBLEMAS) if 'R$' not in x[2] and not x[2].split(' ')[0].isupper()]
            if a: todos[f'menu {g}'] = {'achados': sorted({tuple(x) for x in a}), 'erros': []}
            pg.screenshot(path=f'{OUT}{modo}-{largura}-menu-{g}.png', clip={'x': 0, 'y': 0, 'width': 900, 'height': 300})
            pg.keyboard.press('Escape')
    return todos

def no_modo(pg, modo):
    """Grava o tema escolhido e recarrega (o tema é lido ao abrir)."""
    pg.goto(ERP)
    pg.evaluate(f"() => localStorage.setItem('{CHAVE_TEMA}', '{modo}')")
    pg.reload(); pg.wait_for_timeout(800)


with sync_playwright() as p:
    b = p.chromium.launch()
    pg = b.new_page()
    console = []
    pg.on('console', lambda m: console.append(m.text) if m.type == 'error' else None)
    rel = {}
    for modo in MODOS:
        no_modo(pg, modo)
        for w, h in [(1366, 768), (1920, 1080)]:
            rel[f'{modo}-{w}'] = revisar(pg, w, h, modo)
    b.close()
json.dump({'telas': rel, 'console': console[:50]}, open(OUT + 'relatorio.json', 'w'), ensure_ascii=False, indent=1)
total = 0
for w, t in rel.items():
    total += len(t)
    print(f'== {w}px: {len(t)} telas com algo')
    for r, v in t.items():
        print(' ', r, v['erros'][:2], [a for a in v['achados']][:8])
print('console:', len(console), console[:5])
# sai com 1 quando há o que apontar (a entrega da fase 6 pede a revisão limpa)
sys.exit(1 if total else 0)
