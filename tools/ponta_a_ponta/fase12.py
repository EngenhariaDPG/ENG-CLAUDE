# Ponta a ponta da fase 12 do acabamento (docs/acabamento/fase-12.md): o laudo técnico da inspeção.
#   [F12-R03] a inspeção com uma pergunta não conforme sugere "apto com restrição", com a pendência como recomendação.
#   [F12-R01] na ficha do equipamento, a inspeção abre o laudo ("Laudo técnico"); o parecer e uma recomendação a mais;
#             "Emitir o laudo" grava o LAU e o PDF nos documentos do cliente; "Emitir de novo" só depois de mudar, e
#             cria a revisão 2 do mesmo documento.
#   [F12-R04] a lista das inspeções mostra o número do laudo e a conclusão; o alto da ficha mostra o último laudo.
#   [F12-R02] a ficha do modelo tem a parte "Laudo técnico" (o bloco Conclusão só ali) e a prévia do laudo.
#
# Como rodar (o ERP zerado):
#   (cd app && pnpm build:erp) && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase12.py
# Dados fictícios. As capturas ficam em /tmp/claude-0/e2e8/f12-*.png.
import datetime, json, re, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
erros = []


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def api(pg, cmd, args=None):
    """Chama um comando do ERP aberto na página (o mesmo caminho da tela)."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args or {}])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def dia(desvio):
    return (datetime.date.today() + datetime.timedelta(days=desvio)).isoformat()


def preparar(pg):
    """O modelo pronto da betoneira no tipo, o equipamento na obra e a inspeção com uma não conforme. Devolve
    (equipamento, inspeção, modelo)."""
    m = api(pg, 'equipamento_modelo_usar_pronto', {'chave': 'betoneira'})
    t = api(pg, 'equipamento_tipo_salvar', {'dados': {'nome': 'Betoneira da fase 12', 'campos': [], 'checklist': [],
            'periodicidade': {'numero': 1, 'unidade': 'meses'}, 'modelo_id': m['id']}})
    c = api(pg, 'parceiro_salvar', {'dados': {'nome': 'Locadora Exemplo da Fase 12', 'cliente': True}})
    e = api(pg, 'equipamento_salvar', {'dados': {'parceiro_id': c['id'], 'tipo_id': t['id'], 'identificacao': 'Betoneira 12'}})
    o = api(pg, 'obra_salvar', {'dados': {'nome': 'Residencial Exemplo da Fase 12'}})
    eid = e['resumo']['id']
    api(pg, 'equipamento_levar', {'id': eid, 'ida': {'obra_id': o['resumo']['id'], 'liberacao_inicial': dia(-3)}})
    comeco = api(pg, 'inspecao_comecar', {'equipamento_id': eid})
    # uma foto fictícia (PNG de 1×1) para as perguntas de foto obrigatória
    foto = api(pg, 'inspecao_foto_guardar', {'nome': 'foto.png', 'conteudo':
        'iVBORw0KGgoAAAANSUhEUgAAAAEAAAABCAYAAAAfFcSJAAAADUlEQVR42mP8z8BQDwAEhQGAhKmMIQAAAABJRU5ErkJggg=='})
    itens = []
    for k, i in enumerate(comeco['checklist']):
        r = dict(i, resposta='nao_se_aplica', valor=None, observacao=None, fotos=[foto] if i.get('foto_obrigatoria') else [])
        if i.get('formato', 'conformidade') == 'conformidade':
            r['resposta'] = 'nao_conforme' if i['texto'].startswith('Proteção fixa das polias') else 'conforme'
        itens.append(r)
    ins = api(pg, 'inspecao_registrar', {'dados': {'uuid': '8f0d4c4e-0000-4000-8000-000000000120', 'equipamento_id': eid,
              'data': dia(0), 'itens': itens, 'pendencias': [], 'modelo_id': m['id']}})
    return eid, ins['resumo']['id'], m


def laudo_pela_ficha(pg, eid, iid):
    """[F12-R01] [F12-R03] da ficha à emissão."""
    pg.goto(ERP + f'#/equipamentos/{eid}')
    pg.get_by_role('tab', name='Inspeções').click()
    pg.locator('[data-inspecoes] tbody tr').first.click()
    pg.locator('[data-fazer-laudo]').click()
    pg.wait_for_url(re.compile(rf'#/equipamentos/inspecoes/{iid}/laudo$'), timeout=10000)
    pg.wait_for_selector('[data-conclusao]')
    conferir(pg.locator('[data-conclusao-opcao="apto_com_restricao"]').get_attribute('aria-pressed') == 'true',
             '[F12-R03] a sugestão devia ser "apto com restrição"')
    rec = pg.locator('[data-recomendacoes] input')
    conferir(rec.count() == 1 and 'Proteção fixa das polias' in rec.first.input_value(), '[F12-R03] a pendência devia virar recomendação')
    pg.locator('[data-parecer]').fill('A betoneira pode operar depois de recolocada a proteção das polias.')
    pg.locator('[data-acrescentar-recomendacao]').click()
    rec.last.fill('Treinar o operador antes do uso')
    pg.wait_for_selector('[data-previa] iframe', timeout=20000)
    pg.locator('[data-emitir-laudo]').click()
    pg.wait_for_function("() => document.querySelector('[data-emitir-laudo]')?.textContent.includes('Emitir de novo')", timeout=20000)
    ls = api(pg, 'equipamento_laudo_listar', {'equipamento_id': eid})
    ano = datetime.date.today().year
    conferir(len(ls) == 1 and ls[0]['codigo'] == f'LAU-{ano}-0001' and ls[0]['dados']['conclusao'] == 'apto_com_restricao',
             f'[F12-R01] o laudo emitido: {ls}')
    conferir(len(ls[0]['dados']['recomendacoes']) == 2, '[F12-R01] as duas recomendações não gravaram')
    conferir(pg.locator('[data-emitir-laudo]').is_disabled(), '[F12-R01] "Emitir de novo" devia esperar uma mudança')
    pg.screenshot(path=F + 'f12-laudo.png', full_page=False)
    # emitir de novo como inapto: a revisão 2 do mesmo documento
    pg.locator('[data-conclusao-opcao="inapto"]').click()
    pg.locator('[data-emitir-laudo]').click()
    pg.wait_for_timeout(2500)
    ls = api(pg, 'equipamento_laudo_listar', {'equipamento_id': eid})
    doc = api(pg, 'documento_ver', {'id': ls[0]['documento_id']})
    conferir(ls[0]['emissoes'] == 2 and ls[0]['dados']['conclusao'] == 'inapto' and len(doc['revisoes']) == 2,
             f'[F12-R01] emitir de novo: {ls[0]["emissoes"]}, {len(doc["revisoes"])} revisões')
    conferir(doc['resumo']['dados']['tipo'] == 'laudo', '[F12-R01] o documento devia ser do tipo laudo')
    print('Laudo: a sugestão, a emissão e a revisão 2 do mesmo documento')
    return ls[0]


def ficha(pg, eid, iid, laudo):
    """[F12-R04] o laudo na lista das inspeções e no alto da ficha."""
    pg.goto(ERP + f'#/equipamentos/{eid}')
    pg.wait_for_selector('[data-ultimo-laudo]', timeout=10000)
    conferir('Inapto' in pg.locator('[data-ultimo-laudo]').inner_text(), '[F12-R04] o alto da ficha sem o último laudo')
    pg.get_by_role('tab', name='Inspeções').click()
    link = pg.locator(f'[data-laudo-da-inspecao="{iid}"]')
    conferir(link.inner_text() == laudo['codigo'], '[F12-R04] a lista das inspeções sem o número do laudo')
    print('Ficha: o laudo na lista e no alto')


def modelo(pg, m):
    """[F12-R02] a parte do laudo na ficha do modelo e a prévia do laudo."""
    pg.goto(ERP + f'#/equipamentos/modelos/{m["id"]}')
    pg.wait_for_selector('[data-editor-laudo]')
    rel = pg.locator('[data-editor-relatorio]').first.locator('[data-tipo-bloco-novo] option')
    laudo = pg.locator('[data-editor-laudo] [data-tipo-bloco-novo] option')
    conferir('conclusao' not in [o.get_attribute('value') for o in rel.all()], '[F12-R02] o relatório não devia oferecer a Conclusão')
    conferir('conclusao' in [o.get_attribute('value') for o in laudo.all()], '[F12-R02] o laudo devia oferecer a Conclusão')
    conferir(pg.locator('[data-editor-laudo] [data-bloco="conclusao"]').count() == 1, '[F12-R02] o laudo padrão devia ter a Conclusão')
    pg.locator('[data-qual-previa]').select_option('laudo')
    pg.wait_for_selector('[data-previa] iframe', timeout=20000)
    conferir(pg.locator('[data-motivo-previa]').count() == 0, '[F12-R02] a prévia do laudo não saiu')
    print('Modelo: a parte do laudo e a prévia')


def main():
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page(viewport={'width': 1500, 'height': 950})
        pg.goto(ERP)
        eid, iid, m = preparar(pg)
        l = laudo_pela_ficha(pg, eid, iid)
        ficha(pg, eid, iid, l)
        modelo(pg, m)
        b.close()
    print('\nfase12.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
