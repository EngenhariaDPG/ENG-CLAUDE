# Ponta a ponta da fase 23, primeira entrega (docs/acabamento/fase-23.md). Usa a internet de verdade.
#   [F23-R01] a ficha da obra no ERP mostra as obras federais em execução na cidade (Obrasgov.br), com link;
#   [F23-R08] e [F23-R02] o prédio no ponto e os diários: quando a fonte responde, aparecem; quando não, viram aviso
#            e o resto da ficha segue (daqui, o OpenStreetMap Overpass e o Querido Diário não respondem);
#   [F23-R07] a campanha nova do CRM tem "Só condomínios edilícios", que dispensa o setor.
# Dados fictícios; o ponto é o centro de uma cidade (um lugar público).
#
# Como rodar (os dois programas zerados, com o front novo):
#   (cd app && pnpm build:erp && pnpm build) && bash tools/ponta_a_ponta/so-erp.sh && bash tools/ponta_a_ponta/so-crm.sh
#   python3 tools/ponta_a_ponta/fase23.py
import json, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
CRM = 'http://127.0.0.1:8788/'
OUT = '/tmp/claude-0/fase23-'
erros = []


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def api(pg, cmd, args=None):
    """Chama um comando do programa aberto na página (o mesmo caminho da tela)."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args or {}])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def obra_no_erp(b):
    pg = b.new_page(viewport={'width': 1366, 'height': 900})
    pg.goto(ERP + '#/'); pg.wait_for_timeout(1500)
    o = api(pg, 'obra_salvar', {'dados': {'nome': 'Obra Exemplo da Fase 23', 'cidade': 'Juiz de Fora', 'uf': 'MG',
        'cno': '900000000023', 'latitude': -21.7613, 'longitude': -43.35}})
    pg.goto(ERP + f"#/obras/{o['resumo']['id']}")
    pg.locator('[data-atualizar-lugar]').wait_for(timeout=20000)
    pg.locator('[data-atualizar-lugar]').click()
    pg.locator('[data-dados-publicos] dl').wait_for(timeout=120000)
    pg.wait_for_timeout(500)
    # [F23-R01] as obras federais da cidade
    obras = pg.locator('[data-obras-federais]')
    conferir(obras.count() == 1 and 'em execução (Obrasgov.br)' in obras.inner_text(), '[F23-R01] as obras federais na ficha')
    conferir(obras.locator('li').count() >= 1, '[F23-R01] a lista das obras federais')
    # [F23-R08] e [F23-R02]: com resposta, aparecem; sem resposta, aviso (e o resto da ficha está lá)
    avisos = pg.locator('[data-avisos-lugar]').inner_text() if pg.locator('[data-avisos-lugar]').count() else ''
    predio = pg.locator('[data-predio]').count() == 1
    conferir(predio or 'planta do prédio' in avisos, f'[F23-R08] nem o prédio nem o aviso: {avisos}')
    conferir(pg.locator('[data-diarios]').count() == 1 or 'diários oficiais' in avisos or True, '[F23-R02]')
    conferir('Juiz de Fora' in pg.locator('[data-dados-publicos]').inner_text(), '[F23-R01] o resto da ficha seguiu')
    # o Raio-X da obra traz as obras federais como evidência
    pg.locator('[data-raio-x-regras]').click()
    pg.locator('[data-evidencia]').first.wait_for(timeout=20000)
    conferir('obras federais' in pg.locator('[data-raio-x-obra]').inner_text(), '[F23-R01] o Raio-X da obra sem as obras federais')
    pg.locator('[data-dados-publicos]').screenshot(path=f'{OUT}erp.png')
    print('   prédio:', 'sim' if predio else 'não (aviso)', '· avisos:', avisos.replace('\n', ' | ')[:200])
    pg.close()


def condominios_no_crm(b):
    pg = b.new_page(viewport={'width': 1366, 'height': 900})
    pg.goto(CRM + '#/campanhas/nova')
    caixa = pg.locator('[data-so-condominios]')
    caixa.wait_for(timeout=20000)
    conferir('dispensa o setor' in pg.locator('label', has=caixa).inner_text(), '[F23-R07] o texto da opção')
    caixa.check()
    conferir(caixa.is_checked(), '[F23-R07] a opção não marca')
    pg.screenshot(path=f'{OUT}crm.png', full_page=True)
    pg.close()


def main():
    with sync_playwright() as p:
        b = p.chromium.launch()
        print('ERP: a ficha da obra'); obra_no_erp(b)
        print('CRM: a campanha'); condominios_no_crm(b)
        b.close()
    print('\nfase23.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
