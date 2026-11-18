# Revisão da 0.9: passa por todas as telas do ERP em duas larguras (notebook 1366 e monitor 1920),
# abre cada grupo do menu, e procura: erro de página, erro no console, texto cortado (overflow sem
# reticências) e texto quebrado em controles de uma linha (botões, menus, cabeçalhos de tabela,
# etiquetas). Tira um print de cada tela para conferir de olho.
import json, sys
from playwright.sync_api import sync_playwright
ERP = 'http://127.0.0.1:8799/'
OUT = '/tmp/claude-0/e2e9/revisao/'
import os; os.makedirs(OUT, exist_ok=True)

ROTAS = ['/', '/orcamentos', '/orcamentos/novo', '/orcamentos/1', '/contratos', '/contratos/novo', '/contratos/1',
         '/crm', '/os', '/os/nova', '/os/1', '/financeiro', '/clientes', '/clientes/novo', '/clientes/1',
         '/catalogo', '/catalogo/novo', '/catalogo/1', '/custo-hora', '/empresa', '/config', '/ajuda', '/documentos', '/documentos/1', '/projetos', '/projetos/1', '/mapa',
         '/projetos/mapa', '/config?secao=inicio', '/config?secao=ia', '/config?secao=backup', '/custo-hora']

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
    if (['BUTTON', 'TH'].includes(e.tagName) || e.classList.contains('btn') || e.getAttribute('role') === 'menuitem') {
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
  // a página rola de lado?
  if (document.documentElement.scrollWidth > window.innerWidth + 2) achados.push(['rola de lado', 'HTML', String(document.documentElement.scrollWidth)]);
  return achados;
}"""

def revisar(pg, largura, altura):
    pg.set_viewport_size({'width': largura, 'height': altura})
    todos = {}
    for r in ROTAS:
        erros = []
        pg.on('pageerror', lambda e, l=erros: l.append(str(e)))
        pg.goto(ERP + '#' + r); pg.wait_for_timeout(1800)
        # os cartões de número (rótulo, valor e nota em linhas) são de propósito: ficam de fora
        achados = [x for x in pg.evaluate(PROBLEMAS) if not (x[0] == 'quebrou' and 'R$' in x[2] or x[2][:1].isupper() and x[2].split(' ')[0].isupper() and len(x[2].split(' ')[0]) > 3)]
        nome = (r.strip('/').replace('/', '_') or 'inicio')
        pg.screenshot(path=f'{OUT}{largura}-{nome}.png', full_page=True)
        pg.remove_listener('pageerror', pg.listeners('pageerror')[-1]) if hasattr(pg, 'listeners') else None
        uniq = sorted({tuple(a) for a in achados})
        if uniq or erros:
            todos[r] = {'achados': uniq, 'erros': erros}
    # as abas do Financeiro (as telas do complemento)
    pg.goto(ERP + '#/financeiro'); pg.wait_for_timeout(2000)
    for aba in ['A receber', 'A pagar', 'Conciliação', 'Cobrança', 'Impostos', 'DRE', 'Contador', 'Cadastros']:
        b = pg.get_by_role('tab', name=aba, exact=True)
        if not b.count(): continue
        b.first.click(); pg.wait_for_timeout(900)
        a = [x for x in pg.evaluate(PROBLEMAS) if 'R$' not in x[2]]
        if a: todos[f'financeiro/{aba}'] = {'achados': sorted({tuple(x) for x in a}), 'erros': []}
        pg.screenshot(path=f'{OUT}{largura}-fin-{aba}.png', full_page=True)
    # os grupos do menu abertos
    pg.goto(ERP + '#/'); pg.wait_for_timeout(1200)
    for g in ['Orçamentos e contratos']:  # 1.4: o único grupo com lista (o resto é link direto)
        b = pg.get_by_role('button', name=g)
        if b.count():
            b.first.click(); pg.wait_for_timeout(300)
            a = [x for x in pg.evaluate(PROBLEMAS) if 'R$' not in x[2] and not x[2].split(' ')[0].isupper()]
            if a: todos[f'menu {g}'] = {'achados': sorted({tuple(x) for x in a}), 'erros': []}
            pg.screenshot(path=f'{OUT}{largura}-menu-{g}.png', clip={'x': 0, 'y': 0, 'width': 900, 'height': 300})
            pg.keyboard.press('Escape')
    return todos

with sync_playwright() as p:
    b = p.chromium.launch()
    pg = b.new_page()
    console = []
    pg.on('console', lambda m: console.append(m.text) if m.type == 'error' else None)
    rel = {w: revisar(pg, w, h) for w, h in [(1366, 768), (1920, 1080)]}
    b.close()
json.dump({'telas': rel, 'console': console[:50]}, open(OUT + 'relatorio.json', 'w'), ensure_ascii=False, indent=1)
for w, t in rel.items():
    print(f'== {w}px: {len(t)} telas com algo')
    for r, v in t.items():
        print(' ', r, v['erros'][:2], [a for a in v['achados']][:8])
print('console:', len(console), console[:5])
