# Ponta a ponta da fase 18 do acabamento (docs/acabamento/fase-18.md): as pendências da obra e as do dono do
# equipamento.
#   [F18-R01] na inspeção do celular, a pergunta não conforme mostra quem resolve (o padrão do modelo) e troca com um
#             toque; a pendência fora do checklist também; no ERP, cada pendência fica com o responsável escolhido.
#   [F18-R02] a pergunta do tipo com "responsavel: obra" começa com a obra.
#   [F18-R03] o PDF do celular leva o responsável de cada pendência e o nome do dono do equipamento.
#   [F18-R04] na obra com "só a parte da obra", o celular dá o "Relatório da obra"; o ERP gera o mesmo relatório.
#
# Como rodar (o ERP zerado):
#   (cd app && pnpm build:erp && pnpm build:campo) && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase18.py
# Dados fictícios. As capturas ficam em /tmp/claude-0/e2e8/f18-*.png.
import datetime, json, re, subprocess, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
CAMPO = 'http://127.0.0.1:8796/campo.html'
F = '/tmp/claude-0/e2e8/'
DONO = 'Locadora Exemplo da Fase 18'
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
    """O elevador numa obra com "só a parte da obra" desde ontem. A pergunta "b" é da obra no tipo. Devolve o id."""
    t = api(pg, 'equipamento_tipo_salvar', {'dados': {'nome': 'Elevador da fase 18', 'campos': [],
            'checklist': [{'id': 'a', 'texto': 'Cabo de aço'},
                          {'id': 'b', 'texto': 'Guarda-corpo do pavimento', 'responsavel': 'obra'}],
            'periodicidade': {'numero': 1, 'unidade': 'meses'}}})
    c = api(pg, 'parceiro_salvar', {'dados': {'nome': DONO, 'cliente': True}})
    e = api(pg, 'equipamento_salvar', {'dados': {'parceiro_id': c['id'], 'tipo_id': t['id'], 'identificacao': 'Elevador 18'}})
    o = api(pg, 'obra_salvar', {'dados': {'nome': 'Residencial Exemplo da Fase 18', 'relatorio_so_da_obra': True}})
    ontem = (datetime.date.today() - datetime.timedelta(days=1)).isoformat()
    api(pg, 'equipamento_levar', {'id': e['resumo']['id'], 'ida': {'obra_id': o['resumo']['id'], 'liberacao_inicial': ontem}})
    return e['resumo']['id']


def parear(cel, chave):
    cel.goto(CAMPO)
    cel.locator('[data-texto-qr]').fill(json.dumps({'url': 'http://127.0.0.1:8797', 'chave': chave}))
    cel.locator('[data-parear-texto]').click()
    cel.locator('[data-inicio]').wait_for(timeout=20000)


def inspecao(cel, eid):
    """[F18-R01] [F18-R02] as duas perguntas não conformes e a pendência fora do checklist, cada uma com quem resolve."""
    cel.locator('[data-icone="equipamentos"]').click()
    cel.locator(f'[data-equipamento="{eid}"]').click()
    cel.locator('[data-inspecionar]').click()
    insp = cel.locator('[data-fazer-inspecao]')
    insp.wait_for()
    for k in (1, 2):
        insp.locator(f'[data-item="{k}"] [data-responder="nao_conforme"]').click()
    quem = [insp.locator(f'[data-item="{k}"] [data-responsavel]').get_attribute('data-responsavel') for k in (1, 2)]
    conferir(quem == ['dono', 'obra'], f'[F18-R02] o padrão do modelo: {quem}')
    nomes = insp.locator('[data-item="1"] [data-responsavel-opcao]').all_inner_texts()
    conferir(nomes == [DONO, 'Obra'], f'[F18-R01] os botões de quem resolve: {nomes}')
    # o RT troca o cabo para a obra e devolve o guarda-corpo ao dono
    insp.locator('[data-item="1"] [data-responsavel-opcao="obra"]').click()
    insp.locator('[data-item="2"] [data-responsavel-opcao="dono"]').click()
    insp.locator('[data-acrescentar-pendencia]').click()
    fora = insp.locator('[data-pendencias-fora] [data-texto-pendencia]').last
    fora.fill('Isolamento da área')
    insp.locator('[data-pendencias-fora] [data-responsavel-opcao="obra"]').last.click()
    na_tela = insp.locator('[data-pendencias-fora] [data-responsavel]').last.get_attribute('data-responsavel')
    pressionado = insp.locator('[data-pendencias-fora] [data-responsavel-opcao="obra"]').last.get_attribute('aria-pressed')
    conferir(na_tela == 'obra' and pressionado == 'true', f'[F18-R01] a fora do checklist na tela: {na_tela} {pressionado}')
    cel.screenshot(path=F + 'f18-inspecao.png', full_page=True)
    insp.locator('[data-concluir]').click()
    cel.locator(f'[data-na-fila="{eid}"]').wait_for(timeout=10000)
    print('Inspeção: quem resolve em cada pendência')


def relatorios(cel):
    """[F18-R03] [F18-R04] o PDF completo com os responsáveis e o relatório da obra."""
    cel.locator('[data-ir-inicio]').click()
    cel.locator('[data-icone="inspecoes"]').click()
    cel.locator('[data-inspecao-item]').first.click()
    cel.locator('[data-relatorio]').click()
    cel.wait_for_function("() => (window.__campo?.pdfs ?? []).length >= 1", timeout=10000)
    pdf = cel.evaluate('() => window.__campo.pdfs.at(-1)')
    quem = sorted((p['texto'], p['responsavel']) for p in pdf['novas'])
    conferir(quem == [('Cabo de aço', 'obra'), ('Guarda-corpo do pavimento', 'dono'), ('Isolamento da área', 'obra')],
             f'[F18-R03] as pendências do PDF: {quem}')
    conferir(pdf.get('dono') == DONO and not pdf.get('so_da_obra'), f'[F18-R03] o dono no PDF: {pdf.get("dono")}')
    obra = cel.locator('[data-relatorio-da-obra]')
    conferir(obra.count() == 1, '[F18-R04] o botão do relatório da obra')
    obra.click()
    cel.wait_for_function("() => window.__campo.pdfs.length >= 2", timeout=10000)
    conferir(cel.evaluate('() => window.__campo.pdfs.at(-1).so_da_obra') is True, '[F18-R04] o relatório só com a parte da obra')
    cel.screenshot(path=F + 'f18-relatorios.png', full_page=True)
    print('Relatórios: o completo e o da obra')


def no_erp(pg, cel, eid):
    """A sincronia: no ERP, cada pendência com o responsável; o relatório da obra em PDF."""
    cel.locator('[data-ir-fila]').click()
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_function("() => !document.querySelector('[data-na-fila]')", timeout=30000)
    e = api(pg, 'equipamento_ver', {'id': eid})
    quem = sorted((p['texto'], p.get('responsavel', 'dono')) for p in e['pendencias'] if p['aberta'])
    conferir(quem == [('Cabo de aço', 'obra'), ('Guarda-corpo do pavimento', 'dono'), ('Isolamento da área', 'obra')],
             f'[F18-R01] as pendências no ERP: {quem}')
    ultima = e['inspecoes'][0]['id'] if e.get('inspecoes') else None
    if ultima:
        r = api(pg, 'equipamento_inspecao_relatorio_da_obra', {'inspecao_id': ultima})
        conferir(r['pdf'].startswith('data:application/pdf;base64,'), '[F18-R04] o relatório da obra no ERP')
    else:
        conferir(False, '[F18-R04] a inspeção no ERP')
    print('ERP: os responsáveis e o relatório da obra')


def main():
    servidor = subprocess.Popen([sys.executable, '-m', 'http.server', '8796', '-d', 'app/dist-campo'],
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        with sync_playwright() as p:
            b = p.chromium.launch()
            pg = b.new_page(viewport={'width': 1500, 'height': 950})
            pg.goto(ERP)
            eid = preparar(pg)
            ligado = api(pg, 'campo_salvar', {'ligado': True, 'porta': 8797})
            chave = re.search(r'chave=([0-9a-f]+)', ligado.get('link_ics') or '').group(1)
            pg.wait_for_timeout(6000)  # o vigia liga o servidor de campo
            ctx = b.new_context(viewport={'width': 390, 'height': 844}, device_scale_factor=2, is_mobile=True, has_touch=True)
            cel = ctx.new_page()
            parear(cel, chave)
            inspecao(cel, eid)
            relatorios(cel)
            no_erp(pg, cel, eid)
            b.close()
    finally:
        servidor.terminate()
    print('\nfase18.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
