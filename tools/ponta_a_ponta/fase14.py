# Ponta a ponta da fase 14 do acabamento (docs/acabamento/fase-14.md), na tela de inspeção do Eng ERP (a mesma do
# Eng Campo):
#   [F14-R02] "Acrescentar pendência": a categoria vem das seções do checklist ou é nova; o "Concluir" espera o texto;
#             a pendência abre com a inspeção, com a categoria antes do texto.
#   [F14-R01] o PDF da inspeção fecha com o resumo numerado das pendências em aberto; o editor do modelo mostra o
#             bloco "Resumo das pendências".
#
# Como rodar (o ERP zerado):
#   (cd app && pnpm build:erp) && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase14.py
# Dados fictícios. As capturas ficam em /tmp/claude-0/e2e8/f14-*.png.
import base64, datetime, json, re, subprocess, sys, tempfile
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


def preparar(pg):
    """O balancim do modelo pronto numa obra desde ontem. Devolve (equipamento, modelo)."""
    m = api(pg, 'equipamento_modelo_usar_pronto', {'chave': 'balancim'})
    t = api(pg, 'equipamento_tipo_salvar', {'dados': {'nome': 'Balancim da fase 14', 'campos': [], 'checklist': [],
            'periodicidade': {'numero': 1, 'unidade': 'meses'}, 'modelo_id': m['id']}})
    c = api(pg, 'parceiro_salvar', {'dados': {'nome': 'Locadora Exemplo da Fase 14', 'cliente': True}})
    e = api(pg, 'equipamento_salvar', {'dados': {'parceiro_id': c['id'], 'tipo_id': t['id'], 'identificacao': 'Balancim 14'}})
    o = api(pg, 'obra_salvar', {'dados': {'nome': 'Residencial Exemplo da Fase 14'}})
    eid = e['resumo']['id']
    ontem = (datetime.date.today() - datetime.timedelta(days=1)).isoformat()
    api(pg, 'equipamento_levar', {'id': eid, 'ida': {'obra_id': o['resumo']['id'], 'liberacao_inicial': ontem}})
    return eid, m


def assinar(pg, papel, nome):
    """A assinatura com o mouse: um traço no quadro, o nome e "Guardar a assinatura"."""
    a = pg.locator(f'[data-assinatura="{papel}"]')
    a.locator('input[aria-label="Nome de quem assina"]').fill(nome)
    quadro = a.locator('canvas')
    quadro.scroll_into_view_if_needed()
    c = quadro.bounding_box()
    pg.mouse.move(c['x'] + 20, c['y'] + c['height'] / 2)
    pg.mouse.down()
    for k in range(1, 12):
        pg.mouse.move(c['x'] + 20 + k * 20, c['y'] + c['height'] / 2 + (12 if k % 2 else -12))
    pg.mouse.up()
    a.locator('[data-guardar-assinatura]').click()
    a.locator('img').wait_for(timeout=10000)


def inspecao(pg, eid):
    """[F14-R02] a inspeção com uma pergunta não conforme e uma pendência fora do checklist, de categoria nova."""
    pg.goto(ERP + f'#/equipamentos/{eid}/inspecao')
    insp = pg.locator('[data-fazer-inspecao]')
    insp.wait_for(timeout=15000)
    itens = insp.locator('[data-item]')
    for k in range(itens.count()):
        itens.nth(k).locator('[data-responder="nao_se_aplica"]').last.click()
    # a primeira pergunta de conformidade sem foto obrigatória fica não conforme
    prontos = json.load(open('app/src/erp/gerado/modelos_prontos.json'))
    itens_pronto = next(x for x in prontos if x['chave'] == 'balancim')['dados']['itens']
    k = next(k for k, i in enumerate(itens_pronto)
             if i.get('formato', 'conformidade') == 'conformidade' and not i.get('foto_obrigatoria'))
    insp.locator(f'[data-item="{k + 1}"] [data-responder="nao_conforme"]').click()
    insp.locator('[data-acrescentar-pendencia]').click()
    fora = insp.locator('[data-fora-do-checklist]')
    opcoes = fora.locator('[data-categoria] option').all_inner_texts()
    conferir('Plataforma' in opcoes and 'Nova categoria…' in opcoes, f'[F14-R02] as categorias deviam vir das seções: {opcoes}')
    conferir('texto(s) de pendência' in insp.locator('[data-concluir]').inner_text(), '[F14-R02] o "Concluir" devia esperar o texto')
    fora.locator('[data-categoria]').select_option('+')
    fora.locator('[data-categoria-nova]').fill('Guarda-corpo')
    fora.locator('[data-texto-pendencia]').fill('Corrimão solto no lado da rua')
    assinar(pg, 'Responsável técnico', 'Eng. Fulano de Tal')
    fora.scroll_into_view_if_needed()
    pg.screenshot(path=F + 'f14-inspecao.png', full_page=True)
    insp.locator('[data-concluir]').click()
    pg.wait_for_url(re.compile(rf'#/equipamentos/{eid}$'), timeout=20000)
    ins = api(pg, 'inspecao_listar', {'equipamento_id': eid})
    i = api(pg, 'inspecao_ver', {'id': ins[0]['id']})
    novas = [p['texto'] for p in i['pendencias_novas']]
    conferir(len(novas) == 2 and novas[1] == 'Guarda-corpo: Corrimão solto no lado da rua',
             f'[F14-R02] a pendência fora do checklist devia abrir com a categoria antes: {novas}')
    print('Inspeção: a pendência fora do checklist abriu com a categoria nova')
    return i, novas


def pdf(pg, i, novas):
    """[F14-R01] o PDF da inspeção fecha com o resumo numerado."""
    c = api(pg, 'documento_ver', {'id': i['resumo']['documento_id']})
    r = api(pg, 'documento_conteudo', {'revisao_id': c['revisoes'][0]['id']})
    with tempfile.NamedTemporaryFile(suffix='.pdf') as arq:
        arq.write(base64.b64decode(r['conteudo']))
        arq.flush()
        texto = subprocess.run(['pdftotext', '-layout', arq.name, '-'], capture_output=True, text=True).stdout
        subprocess.run(['pdftoppm', '-png', '-r', '60', '-f', '1', arq.name, F + 'f14-pdf'], check=False)
    resumo = texto[texto.rfind('Resumo das pendências'):] if 'Resumo das pendências' in texto else ''
    conferir(f'1. {novas[0]}' in resumo and f'2. {novas[1]}' in resumo, f'[F14-R01] o resumo no fim do PDF: {resumo[:300]}')
    conferir(resumo.find('Resumo das pendências') < resumo.find('Assinaturas') or 'Assinaturas' not in resumo,
             '[F14-R01] o resumo devia vir antes das assinaturas')
    print('PDF: o resumo numerado das pendências no fim')


def modelo(pg, m):
    """[F14-R01] o editor do modelo mostra o bloco, antes das assinaturas."""
    pg.goto(ERP + f'#/equipamentos/modelos/{m["id"]}')
    pg.wait_for_selector('[data-editor-relatorio]')
    blocos = [b.get_attribute('data-bloco') for b in pg.locator('[data-editor-relatorio]').first.locator('[data-bloco]').all()]
    conferir(blocos[-2:] == ['resumo_pendencias', 'assinaturas'], f'[F14-R01] os blocos do modelo pronto: {blocos}')
    print('Modelo: o bloco "Resumo das pendências" antes das assinaturas')


def main():
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page(viewport={'width': 1300, 'height': 950})
        pg.goto(ERP)
        eid, m = preparar(pg)
        i, novas = inspecao(pg, eid)
        pdf(pg, i, novas)
        modelo(pg, m)
        b.close()
    print('\nfase14.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
