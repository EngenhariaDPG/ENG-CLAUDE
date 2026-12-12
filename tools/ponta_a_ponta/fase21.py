# Ponta a ponta da fase 21 (docs/acabamento/fase-21.md): o botão Áreas no lugar dos grupos do menu do topo.
#   [F21-R01] no ERP e no CRM, o topo tem o botão Áreas e o nome da tela aberta; os grupos do menu saíram;
#             as teclas Alt+número continuam.
#   [F21-R02] o botão abre o painel com as telas do menu em blocos; a tela aberta em destaque; Esc fecha e devolve
#             o foco ao botão; clique fora fecha; escolher um bloco abre a tela e fecha o painel.
#   [F21-R03] a tela Hoje continua com os blocos (e a lista "Precisa de você", quando há o que fazer).
#
# Como rodar (os dois programas zerados, com o front novo):
#   (cd app && pnpm build:erp && pnpm build) && bash tools/ponta_a_ponta/so-erp.sh && bash tools/ponta_a_ponta/so-crm.sh
#   python3 tools/ponta_a_ponta/fase21.py
import sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
CRM = 'http://127.0.0.1:8788/'
OUT = '/tmp/claude-0/fase21-'
erros = []

# as telas que cada painel tem de mostrar (parte do menu de cada programa)
TELAS = {
    'ERP': ['Hoje', 'Projetos', 'Orçamentos', 'Contratos', 'Ordens de serviço', 'Equipamentos', 'Documentos'],
    'CRM': ['Hoje', 'Empresas', 'Funil', 'Propostas', 'Campanhas', 'Resultados'],
}
# uma tela com Alt+número em cada programa: (tecla, caminho, nome ao lado do botão)
ATALHO = {'ERP': ('5', '#/contratos', 'Contratos'), 'CRM': ('4', '#/funil', 'Funil')}


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def nome_atual(pg):
    a = pg.locator('[data-area-atual]')
    return a.inner_text().strip() if a.count() else ''


def programa(pg, qual, url):
    print(f'\n{qual}')
    pg.goto(url + '#/')
    pg.locator('[data-botao-areas]').wait_for(timeout=20000)
    pg.wait_for_timeout(1500)
    topo = pg.locator('header').first
    # [F21-R01] o topo: o botão, o nome da tela, nada dos grupos antigos
    conferir(topo.locator('[data-grupo]').count() == 0, f'[F21-R01] {qual}: os grupos do menu ainda no topo')
    conferir(topo.locator('[data-botao-areas]').inner_text().strip() == 'Áreas', f'[F21-R01] {qual}: o botão não diz Áreas')
    conferir(nome_atual(pg) == 'Hoje', f'[F21-R01] {qual}: na Hoje, o nome ao lado é "{nome_atual(pg)}"')
    # [F21-R03] a tela Hoje com os blocos
    conferir(pg.locator('main [data-blocos] [data-bloco]').count() >= 4, f'[F21-R03] {qual}: a Hoje sem os blocos')

    # [F21-R02] abrir: todas as telas, a aberta em destaque e com o foco
    pg.locator('[data-botao-areas]').click()
    painel = pg.locator('[data-painel-areas]')
    conferir(painel.is_visible(), f'[F21-R02] {qual}: o painel não abriu')
    nomes = [t.strip() for t in painel.locator('[data-area] > div:not(.kbd)').all_inner_texts()]
    faltam = [t for t in TELAS[qual] if t not in nomes]
    conferir(not faltam, f'[F21-R02] {qual}: faltam no painel {faltam}')
    conferir(painel.locator('[data-area][aria-current=page]').get_attribute('data-area') == '/',
             f'[F21-R02] {qual}: a tela aberta sem destaque')
    focado = pg.evaluate("() => document.activeElement?.dataset?.area ?? null")
    conferir(focado == '/', f'[F21-R02] {qual}: o foco não foi para a tela aberta ({focado})')
    conferir(painel.locator('.icone-app').count() >= len(TELAS[qual]) - 1, f'[F21-R02] {qual}: blocos sem o ícone da área')
    conferir(painel.locator('.kbd', has_text='Alt').count() >= 3, f'[F21-R02] {qual}: blocos sem a tecla Alt')
    pg.screenshot(path=f'{OUT}{qual.lower()}-painel.png')
    # as setas andam entre os blocos
    pg.keyboard.press('ArrowRight')
    focado = pg.evaluate("() => document.activeElement?.dataset?.area ?? null")
    conferir(focado not in (None, '/'), f'[F21-R02] {qual}: a seta não andou ({focado})')
    # Esc fecha e devolve o foco ao botão
    pg.keyboard.press('Escape')
    conferir(painel.count() == 0, f'[F21-R02] {qual}: Esc não fechou')
    no_botao = pg.evaluate("() => document.activeElement?.hasAttribute('data-botao-areas') ?? false")
    conferir(no_botao, f'[F21-R02] {qual}: o foco não voltou ao botão')
    # clique fora fecha
    pg.locator('[data-botao-areas]').click()
    pg.mouse.click(5, 700)
    conferir(painel.count() == 0, f'[F21-R02] {qual}: clique fora não fechou')
    # escolher um bloco abre a tela e fecha
    tecla, caminho, nome = ATALHO[qual]
    pg.locator('[data-botao-areas]').click()
    painel.locator(f'[data-area="{caminho[1:]}"]').click()
    pg.wait_for_timeout(800)
    conferir(pg.url.endswith(caminho), f'[F21-R02] {qual}: o bloco não abriu {caminho} ({pg.url})')
    conferir(painel.count() == 0, f'[F21-R02] {qual}: o painel ficou aberto depois de escolher')
    conferir(nome_atual(pg) == nome, f'[F21-R01] {qual}: o nome ao lado é "{nome_atual(pg)}", esperado {nome}')
    # [F21-R01] Alt+número continua (também com o painel aberto, que fecha)
    pg.goto(url + '#/')
    pg.wait_for_timeout(800)
    pg.locator('[data-botao-areas]').click()
    pg.keyboard.press(f'Alt+{tecla}')
    pg.wait_for_timeout(800)
    conferir(pg.url.endswith(caminho), f'[F21-R01] {qual}: Alt+{tecla} não abriu {caminho} ({pg.url})')
    conferir(painel.count() == 0, f'[F21-R01] {qual}: Alt+{tecla} não fechou o painel')
    print('  ', len(nomes), 'telas no painel; nome ao lado:', nome_atual(pg))
    if qual == 'ERP':
        # [F21-R02] os mesmos blocos da tela Hoje: as abas com ícone próprio; a aba aberta tem o nome dela
        pg.goto(url + '#/')
        pg.wait_for_timeout(800)
        hoje = sorted(pg.locator('main [data-bloco]').evaluate_all('(e) => e.map((x) => x.dataset.bloco)'))
        pg.locator('[data-botao-areas]').click()
        no_painel = pg.locator('[data-painel-areas] [data-area]').evaluate_all('(e) => e.map((x) => x.dataset.area)')
        faltam = [c for c in hoje if c not in no_painel]
        conferir(not faltam, f'[F21-R02] ERP: blocos da Hoje fora do painel: {faltam}')
        pg.keyboard.press('Escape')
        pg.goto(url + '#/obras'); pg.wait_for_timeout(800)
        conferir(nome_atual(pg) == 'Obras', f'[F21-R01] ERP: em Obras o nome ao lado é "{nome_atual(pg)}"')


def main():
    with sync_playwright() as p:
        b = p.chromium.launch()
        for qual, url in (('ERP', ERP), ('CRM', CRM)):
            pg = b.new_page(viewport={'width': 1366, 'height': 820})
            programa(pg, qual, url)
            pg.close()
        b.close()
    print('\nfase21.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
