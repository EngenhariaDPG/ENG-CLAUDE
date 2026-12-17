# Ponta a ponta do JF Obras (o programa avulso das obras do CNO), no navegador, com o servidor de teste
# `eng-obras-servir` (o mesmo registro de comandos do .exe) e uma "Receita" de teste com o cno.zip de exemplo
# (dados fictícios). Confere o caminho de uso inteiro:
#   1. Configurações: a cidade, as situações e o ponto de saída;
#   2. Atualizar a base: baixa o cno.zip, lê Juiz de Fora e põe as obras no centro da cidade (daqui o OpenStreetMap
#      não responde: a busca do endereço vira aviso e as obras ficam "aproximadas");
#   3. Obras: a lista com as abas; a ficha marca a visita com anotação e descarta outra com o motivo;
#   4. Mapa: as obras no mapa; "Acertar o ponto" grava o lugar com um clique;
#   5. Rotas: escolhe duas obras, salva pela distância e confere o link do Google Maps;
#   6. Celular (o JF Obras para Android): as telas a 390 px, sem passar da largura, e a ficha pelo cartão.
# Tira um print de cada tela a 1366, a 1920 e a 390 px.
#
# Como rodar:
#   (cd app && pnpm build:obras) && cargo build -p eng-cno --bin eng-cno-exemplo \
#     && cargo build -p eng-obras --features servir --bin eng-obras-servir && python3 tools/ponta_a_ponta/obras.py
import json, os, shutil, subprocess, sys, time
from playwright.sync_api import sync_playwright

T = '/home/claude/src/target/debug/'
F = '/tmp/claude-0/obras-e2e/'
PORTA, PORTA_RECEITA = 8797, 8798
URL = f'http://127.0.0.1:{PORTA}/'
erros = []


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def api(pg, cmd, args=None):
    """Chama um comando como a tela."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args or {}])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1])


def subir():
    """A Receita de teste e o JF Obras com uma pasta de dados zerada."""
    shutil.rmtree(F, ignore_errors=True)
    os.makedirs(F + 'receita')
    subprocess.run([T + 'eng-cno-exemplo', F + 'receita/cno.zip'], check=True)
    receita = subprocess.Popen([sys.executable, '-m', 'http.server', str(PORTA_RECEITA), '-d', F + 'receita'],
                               stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    env = {**os.environ, 'ENG_CNO_URL': f'http://127.0.0.1:{PORTA_RECEITA}/cno.zip', 'ENG_CNO_DIR': F + 'cno',
           'ENG_CNO_ESPERA_MS': '50'}
    obras = subprocess.Popen([T + 'eng-obras-servir', str(PORTA), F + 'dados', 'app/dist-obras'], env=env,
                             stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(1.5)
    return receita, obras


def configurar(pg):
    """1. A cidade e o ponto de saída (clique no mapa)."""
    pg.locator('[data-tela=config]').click()
    pg.locator('[data-cidade]').fill('Juiz de Fora')
    pg.locator('[data-uf]').select_option('MG')
    pg.locator('[data-adicionar-cidade]').click()
    conferir('Juiz de Fora/MG' in pg.locator('[data-cidades]').inner_text(), 'a cidade não entrou')
    pg.locator('[data-escolher-saida]').click()
    mapa = pg.locator('[data-mapa-obras]')
    mapa.wait_for()
    pg.wait_for_timeout(500)
    # o ponto de saída vem pelo comando (o clique no mapa do Brasil inteiro cairia longe)
    cfg = api(pg, 'config_ler')
    cfg['partida'] = {'nome': 'Escritório', 'lat': -21.7613, 'lon': -43.35}
    cfg['cidades'] = [{'cidade': 'Juiz de Fora', 'uf': 'MG'}]
    cfg['situacoes'] = ['ativa', 'paralisada']
    api(pg, 'config_salvar', {'config': cfg})
    pg.reload()
    pg.locator('[data-tela=config]').click()
    pg.locator('[data-salvar-config]').wait_for()
    conferir('Escritório' in pg.locator('[data-tela-config]').inner_text(), 'o ponto de saída não aparece')
    pg.screenshot(path=F + 'obras-1-config.png', full_page=True)


def atualizar(pg):
    """2. Baixa a base e espera acabar."""
    pg.locator('[data-atualizar]').click()
    for _ in range(120):
        pg.wait_for_timeout(500)
        e = api(pg, 'obras_estado')
        if not e['tarefa']['ativo']:
            break
    conferir(not e['tarefa']['erro'], f"a atualização deu erro: {e['tarefa']['erro']}")
    conferir(e['obras'] == 3, f"esperava 3 obras de Juiz de Fora (ativas e paralisadas), veio {e['obras']}")
    print('   resultado:', e['tarefa']['resultado'])


def lista_e_ficha(pg):
    """3. A lista, a ficha, a visita e o descarte."""
    pg.locator('[data-tela=obras]').click()
    lista = pg.locator('[data-lista-obras]')
    lista.wait_for(timeout=10000)
    conferir(lista.locator('tbody tr').count() == 3, f'a lista não tem as 3 obras: {lista.locator("tbody tr").count()}')
    pg.locator('[data-obra="900000000001"]').click()
    ficha = pg.locator('[data-ficha-obra="900000000001"]')
    ficha.wait_for()
    ficha.locator('[data-visitada]').check()
    ficha.locator('[data-anotacao]').fill('Falei com o mestre de obras; voltar em janeiro')
    ficha.locator('[data-interesse]').check()
    pg.screenshot(path=F + 'obras-2-ficha.png')
    pg.locator('[data-salvar-marcacao]').click()
    pg.wait_for_timeout(600)
    o = [x for x in api(pg, 'obras_listar', {'filtro': 'visitadas'})['obras'] if x['cno'] == '900000000001']
    conferir(bool(o) and o[0]['marcacao']['interesse'] == 'interesse', 'a visita e o interesse não gravaram')
    pg.locator('[data-obra="900000000003"]').click()
    f3 = pg.locator('[data-ficha-obra="900000000003"]')
    f3.locator('[data-descartar]').check()
    f3.locator('[data-motivo]').fill('Casa, obra pequena')
    pg.locator('[data-salvar-marcacao]').click()
    pg.wait_for_timeout(600)
    abas = pg.locator('[role=tab]').all_inner_texts()
    conferir(any(a.startswith('A visitar') and a.endswith('1') for a in abas), f'a aba A visitar não tem 1: {abas}')


def mapa(pg):
    """4. O mapa e o ponto acertado."""
    pg.locator('[data-obra="900000000002"]').click()
    pg.locator('[data-ficha-obra="900000000002"]').get_by_text('Acertar o ponto no mapa').click()
    pg.locator('[data-acertando]').wait_for()
    caixa = pg.locator('[data-mapa-obras]').bounding_box()
    pg.mouse.click(caixa['x'] + caixa['width'] * 0.6, caixa['y'] + caixa['height'] * 0.4)
    pg.wait_for_timeout(800)
    o = api(pg, 'obras_listar', {'busca': '900000000002'})['obras'][0]
    conferir(o['aproximado'] is False, 'o ponto acertado continua aproximado')
    pg.locator('[data-filtro-mapa]').select_option('todas')
    pg.wait_for_timeout(800)
    conferir(pg.locator('.leaflet-interactive').count() >= 3, 'o mapa não desenhou as obras')
    pg.screenshot(path=F + 'obras-3-mapa.png')


def rota(pg):
    """5. Duas obras na rota, salva pela distância, link do Google Maps."""
    pg.locator('[data-tela=obras]').click()
    pg.locator('[data-obra="900000000001"] [data-escolher]').check()
    pg.locator('[data-obra="900000000002"] [data-escolher]').check()
    pg.locator('[data-montar-rota]').click()
    pg.locator('[data-nome-rota]').fill('Terça, Juiz de Fora')
    pg.locator('[data-salvar-rota]').click()
    pg.locator('[data-rota-aberta]').wait_for(timeout=10000)
    conferir(pg.locator('[data-paradas] li').count() == 2, 'a rota não tem as 2 paradas')
    r = api(pg, 'rotas_listar')[0]
    pronta = api(pg, 'rota_abrir', {'id': r['id']})
    conferir(pronta['trechos'] and 'origin=-21.761300,-43.350000' in pronta['trechos'][0]['url'], 'o link do Maps sem a saída')
    pg.locator('[data-paradas] [data-visitar]').nth(1).click()
    pg.wait_for_timeout(600)
    conferir('Visitada' in pg.locator('[data-paradas] li').nth(1).inner_text(), 'a visita pela rota não marcou')
    pg.screenshot(path=F + 'obras-4-rota.png')


def filtros(pg):
    """6. Tamanho (faixa de m²), pessoa física ou jurídica e a ordem."""
    pg.locator('[data-tela=obras]').click()
    lista = pg.locator('[data-lista-obras] tbody tr')
    pg.locator('[data-tamanho]').select_option(label='Pequena (até 500 m²)')
    pg.wait_for_timeout(600)
    conferir(lista.count() == 0, f'a faixa Pequena não devia ter obras (todas têm 1.501 m²): {lista.count()}')
    pg.locator('[data-tamanho]').select_option(label='Média (500 a 2.000 m²)')
    pg.wait_for_timeout(600)
    conferir(lista.count() == 3, f'a faixa Média devia ter as 3 obras: {lista.count()}')
    conferir('Média' in lista.first.inner_text(), 'a linha não mostra a faixa')
    pg.locator('[data-pessoa]').select_option(label='Só pessoa física')
    pg.wait_for_timeout(600)
    conferir(lista.count() == 1 and 'CASA EXEMPLO' in lista.first.inner_text(), 'o filtro de pessoa física')
    pg.locator('[data-pessoa]').select_option(label='PJ e PF')
    pg.locator('[data-ordem]').select_option(label='Pessoa física primeiro')
    pg.wait_for_timeout(600)
    conferir('PF' in lista.first.locator('[data-pessoa-obra]').inner_text(), 'a ordem pessoa física primeiro')
    pg.screenshot(path=F + 'obras-5-filtros.png')
    pg.locator('[data-tamanho]').select_option(label='Todos os tamanhos')
    pg.locator('[data-ordem]').select_option(label='Mais novas na base')


def celular(pg):
    """6. O tamanho de celular (o JF Obras para Android): as telas pelas abas de baixo, as obras em cartões, a ficha
    por cima e nada passando da largura da tela."""
    pg.set_viewport_size({'width': 390, 'height': 844})
    for t in ['obras', 'mapa', 'rotas', 'config']:
        pg.locator(f'[data-tela={t}]').click()
        pg.wait_for_timeout(700)
        largura = pg.evaluate('document.documentElement.scrollWidth')
        conferir(largura <= 392, f'[celular] a tela {t} passa da largura: {largura}px')
        pg.screenshot(path=F + f'obras-celular-{t}.png', full_page=True)
    pg.locator('[data-tela=obras]').click()
    pg.locator('[data-cartao-obra]').first.click()
    pg.locator('[data-ficha-obra]').wait_for()
    pg.wait_for_timeout(400)
    pg.screenshot(path=F + 'obras-celular-ficha.png')
    pg.keyboard.press('Escape')


def main():
    receita, obras = subir()
    try:
        with sync_playwright() as p:
            b = p.chromium.launch()
            pg = b.new_page(viewport={'width': 1366, 'height': 860})
            msgs = []
            pg.on('pageerror', lambda e: msgs.append(str(e)))
            pg.goto(URL)
            pg.locator('[data-tela=obras]').wait_for(timeout=15000)
            print('configurar'); configurar(pg)
            print('atualizar'); atualizar(pg)
            print('lista e ficha'); lista_e_ficha(pg)
            try:
                print('mapa'); mapa(pg)
            except Exception:
                pg.screenshot(path=F + 'falhou.png', full_page=True)
                raise
            print('rota'); rota(pg)
            print('filtros'); filtros(pg)
            pg.set_viewport_size({'width': 1920, 'height': 1080})
            for t in ['obras', 'mapa', 'rotas', 'config']:
                pg.locator(f'[data-tela={t}]').click()
                pg.wait_for_timeout(700)
                pg.screenshot(path=F + f'obras-1920-{t}.png')
            print('celular'); celular(pg)
            conferir(not msgs, f'erros de página: {msgs}')
            b.close()
    finally:
        obras.terminate()
        receita.terminate()
    if erros:
        print('FALHOU:', len(erros)); sys.exit(1)
    print('JF Obras: tudo certo')


if __name__ == '__main__':
    main()
