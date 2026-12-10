# Ponta a ponta da fase 16 do acabamento (docs/acabamento/fase-16.md): o histórico, o laudo e os modelos no Eng Campo.
#   [F16-R04] a inspeção começa pelas "Pendências da última visita": o "Concluir" espera a resposta de cada uma.
#   [F16-R01] a ficha mostra o histórico do ERP; o PDF desce na primeira vez que abre e fica guardado.
#   [F16-R02] o laudo técnico da inspeção do ERP: a sugestão, o número provisório no PDF; depois da importação, o LAU.
#   [F16-R03] o modelo de um pronto, a prévia em PDF, o tipo novo com ele e o equipamento desse tipo; no ERP, tudo
#             entra pelo "Aceitar tudo", na ordem certa.
#
# Como rodar (o ERP zerado):
#   (cd app && pnpm build:erp && pnpm build:campo) && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase16.py
# Dados fictícios. As capturas ficam em /tmp/claude-0/e2e8/f16-*.png.
import datetime, json, re, subprocess, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
CAMPO = 'http://127.0.0.1:8796/campo.html'
F = '/tmp/claude-0/e2e8/'
UUID = '8f0d4c4e-0000-4000-8000-000000000161'
ANO = datetime.date.today().year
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
    """O elevador numa obra desde ontem e a inspeção do ERP com o cabo não conforme. Devolve (equipamento, inspeção)."""
    t = api(pg, 'equipamento_tipo_salvar', {'dados': {'nome': 'Elevador da fase 16', 'campos': [],
            'checklist': [{'id': 'a', 'texto': 'Cabo de aço'}, {'id': 'b', 'texto': 'Freio'}],
            'periodicidade': {'numero': 1, 'unidade': 'meses'}}})
    c = api(pg, 'parceiro_salvar', {'dados': {'nome': 'Locadora Exemplo da Fase 16', 'cliente': True}})
    e = api(pg, 'equipamento_salvar', {'dados': {'parceiro_id': c['id'], 'tipo_id': t['id'], 'identificacao': 'Elevador 16'}})
    o = api(pg, 'obra_salvar', {'dados': {'nome': 'Residencial Exemplo da Fase 16'}})
    eid = e['resumo']['id']
    ontem = (datetime.date.today() - datetime.timedelta(days=1)).isoformat()
    api(pg, 'equipamento_levar', {'id': eid, 'ida': {'obra_id': o['resumo']['id'], 'liberacao_inicial': ontem}})
    i = api(pg, 'inspecao_registrar', {'dados': {'uuid': UUID, 'equipamento_id': eid, 'data': ontem, 'pendencias': [],
        'itens': [{'id': 'a', 'texto': 'Cabo de aço', 'resposta': 'nao_conforme', 'observacao': 'Fios partidos'},
                  {'id': 'b', 'texto': 'Freio', 'resposta': 'conforme'}]}})
    return eid, i['resumo']['id']


def parear(cel, chave):
    cel.goto(CAMPO)
    cel.locator('[data-texto-qr]').fill(json.dumps({'url': 'http://127.0.0.1:8797', 'chave': chave}))
    cel.locator('[data-parear-texto]').click()
    cel.locator('[data-inicio]').wait_for(timeout=20000)
    icones = [i.get_attribute('data-icone') for i in cel.locator('[data-icone]').all()]
    conferir('modelos' in icones, f'[F16-R03] sem o ícone Modelos: {icones}')


def anotacoes(cel):
    return cel.evaluate('() => window.__campo || {pdfs: [], abertos: [], previas: []}')


def pendencias(cel, eid):
    """[F16-R04] as pendências da última visita primeiro; o "Concluir" espera a resposta."""
    cel.locator('[data-icone="equipamentos"]').click()
    cel.locator(f'[data-equipamento="{eid}"]').click()
    cel.locator('[data-inspecionar]').click()
    insp = cel.locator('[data-fazer-inspecao]')
    insp.wait_for()
    secao = insp.locator('[data-pendencias-abertas]')
    conferir('Pendências da última visita (1)' in secao.inner_text(), '[F16-R04] a parte das pendências da última visita')
    conferir('Fios partidos' in secao.inner_text(), '[F16-R04] a observação de quando a pendência abriu')
    for k in (1, 2):
        insp.locator(f'[data-item="{k}"] [data-responder="conforme"]').click()
    concluir = insp.locator('[data-concluir]')
    conferir(concluir.is_disabled() and 'última visita' in concluir.inner_text(), f'[F16-R04] o Concluir: {concluir.inner_text()}')
    cel.screenshot(path=F + 'f16-pendencias.png', full_page=True)
    secao.locator('[data-corrigido]').first.click()
    conferir(concluir.is_enabled(), '[F16-R04] o Concluir devia liberar com a resposta')
    concluir.click()
    cel.locator(f'[data-na-fila="{eid}"]').wait_for(timeout=10000)
    print('Pendências da última visita: a resposta antes de concluir')


def historico(cel, eid):
    """[F16-R01] o histórico do ERP na ficha; o PDF desce na primeira vez."""
    cel.locator('[data-ir-inicio]').click()
    cel.locator('[data-icone="equipamentos"]').click()
    cel.locator(f'[data-equipamento="{eid}"]').click()
    item = cel.locator('[data-historico] [data-item-historico^="INS-"]').first
    item.wait_for()
    conferir('Baixar o PDF' in item.inner_text(), f'[F16-R01] o PDF ainda não devia estar no celular: {item.inner_text()}')
    item.click()
    cel.wait_for_function("() => (window.__campo?.abertos ?? []).length > 0", timeout=20000)
    conferir('Abrir' in item.inner_text(), '[F16-R01] depois de abrir, o PDF fica guardado')
    cel.screenshot(path=F + 'f16-historico.png', full_page=True)
    print('Histórico: a inspeção do ERP e o PDF guardado')


def laudo(cel):
    """[F16-R02] o laudo da inspeção do ERP: a sugestão e o PDF com o número provisório."""
    cel.locator('[data-ir-inicio]').click()
    cel.locator('[data-icone="inspecoes"]').click()
    cel.locator(f'[data-inspecao-item="{UUID}"]').click()
    cel.locator('[data-abrir-laudo]').click()
    tela = cel.locator(f'[data-laudo="{UUID}"]')
    tela.wait_for(timeout=10000)
    conferir(tela.locator('[data-conclusao-opcao="apto_com_restricao"]').get_attribute('aria-pressed') == 'true',
             '[F16-R02] a sugestão devia ser apto com restrição')
    conferir(tela.locator('[data-recomendacao="0"]').input_value() == 'Corrigir: Cabo de aço', '[F16-R02] a recomendação sugerida')
    conferir('provisório' in tela.locator('[data-numero-laudo]').inner_text(), '[F16-R02] o número provisório')
    tela.locator('[data-parecer]').fill('Pode operar depois da troca do cabo de aço.')
    tela.locator('[data-guardar-laudo]').click()
    tela.locator('[data-pdf-laudo]').click()
    cel.wait_for_function("() => (window.__campo?.pdfs ?? []).some((p) => p.conclusao)", timeout=10000)
    pdf = [p for p in anotacoes(cel)['pdfs'] if p.get('conclusao')][-1]
    numero = next((v['valor'] for v in pdf['valores'] if v['chave'] == 'laudo'), '')
    conferir('provisório' in numero and pdf['conclusao']['situacao'] == 'apto_com_restricao', f'[F16-R02] o PDF do laudo: {numero}')
    cel.screenshot(path=F + 'f16-laudo.png', full_page=True)
    print('Laudo: a sugestão, a mudança na fila e o PDF com o número provisório')


def modelos(cel):
    """[F16-R03] o modelo de um pronto, a prévia, o tipo novo e o equipamento desse tipo."""
    cel.locator('[data-ir-inicio]').click()
    cel.locator('[data-icone="modelos"]').click()
    cel.locator('[data-escolher-pronto]').select_option('balancim')
    cel.locator('[data-usar-pronto]').click()
    ed = cel.locator('[data-editar-modelo]')
    ed.wait_for()
    conferir(ed.locator('[data-aviso-pronto]').count() == 1, '[F16-R03] o aviso de conferir o pronto')
    ed.locator('[data-nome]').fill('Balancim da Fase 16')
    ed.locator('[data-previa-relatorio]').click()
    ed.locator('[data-previa-laudo]').click()
    cel.wait_for_function("() => (window.__campo?.previas ?? []).length >= 2", timeout=10000)
    ed.locator('[data-salvar-modelo]').click()
    ed.locator('[data-tipo-do-modelo]').wait_for()
    ed.locator('[data-tipo-nome]').fill('Balancim elevatório da Fase 16')
    ed.locator('[data-criar-tipo]').click()
    ed.locator('[data-tipo-do-modelo] [data-tipo]').wait_for()
    cel.screenshot(path=F + 'f16-modelo.png', full_page=True)
    cel.locator('[data-ir-inicio]').click()
    cel.locator('[data-icone="equipamentos"]').click()
    cel.locator('[data-novo-equipamento-abrir]').click()
    tipos = cel.locator('[data-tipos-do-celular] option')
    conferir(tipos.all_inner_texts() == ['Balancim elevatório da Fase 16'], f'[F16-R03] o tipo novo no equipamento: {tipos.all_inner_texts()}')
    cel.locator('[data-cliente]').select_option(label='Locadora Exemplo da Fase 16')
    cel.locator('[data-tipo]').select_option(label='Balancim elevatório da Fase 16')
    cel.locator('[data-identificacao]').fill('Balancim F16')
    cel.locator('[data-salvar-equipamento]').click()
    cel.locator('[data-inspecionar]').wait_for(timeout=10000)
    print('Modelos: o modelo do pronto, a prévia, o tipo novo e o equipamento desse tipo')


def no_erp(pg, cel, iid):
    """A sincronia e o "Aceitar tudo": o modelo, o tipo, o equipamento e o laudo com o número do ERP."""
    cel.locator('[data-ir-fila]').click()
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_function("() => [...document.querySelectorAll('[data-mudanca-na-fila]')].every((m) => m.textContent.includes('No ERP'))", timeout=30000)
    tudo = api(pg, 'campo_mudancas_aceitar_tudo', {})
    conferir(not tudo['falharam'], f'falharam: {tudo["falharam"]}')
    m = [x for x in api(pg, 'equipamento_modelo_listar', {}) if x['dados']['nome'] == 'Balancim da Fase 16']
    conferir(len(m) == 1 and m[0]['pronto'] == 'balancim', f'[F16-R03] o modelo no ERP: {m}')
    t = [x for x in api(pg, 'equipamento_tipo_listar', {}) if x['dados']['nome'] == 'Balancim elevatório da Fase 16']
    conferir(len(t) == 1 and m and t[0]['dados']['modelo_id'] == m[0]['id'], f'[F16-R03] o tipo no ERP: {t}')
    eq = api(pg, 'equipamento_listar', {'tipo_id': t[0]['id']}) if t else []
    conferir(any(e['identificacao'] == 'Balancim F16' for e in eq), '[F16-R03] o equipamento do tipo novo no ERP')
    l = api(pg, 'equipamento_laudo_da_inspecao', {'inspecao_id': iid})
    codigo = (l.get('laudo') or {}).get('codigo')
    conferir(codigo == f'LAU-{ANO}-0001', f'[F16-R02] o laudo no ERP: {codigo}')
    # a sincronia de volta: o celular troca o número provisório pelo do ERP
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_timeout(4000)
    cel.locator('[data-ir-inicio]').click()
    cel.locator('[data-icone="inspecoes"]').click()
    cel.locator(f'[data-inspecao-item="{UUID}"]').click()
    conferir(f'LAU-{ANO}-0001' in cel.locator('[data-abrir-laudo]').inner_text(), '[F16-R02] o botão do laudo com o número')
    cel.locator('[data-abrir-laudo]').click()
    conferir(f'LAU-{ANO}-0001' in cel.locator('[data-numero-laudo]').inner_text(), '[F16-R02] o número definitivo no celular')
    antes = len(anotacoes(cel)['pdfs'])
    cel.locator('[data-pdf-laudo]').click()
    cel.wait_for_function(f"() => (window.__campo?.pdfs ?? []).length > {antes}", timeout=10000)
    numero = next((v['valor'] for v in anotacoes(cel)['pdfs'][-1]['valores'] if v['chave'] == 'laudo'), '')
    conferir(numero == f'LAU-{ANO}-0001', f'[F16-R02] o PDF do celular depois da sincronia: {numero}')
    print(f'ERP: o modelo, o tipo, o equipamento e o laudo {codigo}')


def main():
    servidor = subprocess.Popen([sys.executable, '-m', 'http.server', '8796', '-d', 'app/dist-campo'],
                                stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    try:
        with sync_playwright() as p:
            b = p.chromium.launch()
            pg = b.new_page(viewport={'width': 1500, 'height': 950})
            pg.goto(ERP)
            eid, iid = preparar(pg)
            ligado = api(pg, 'campo_salvar', {'ligado': True, 'porta': 8797})
            chave = re.search(r'chave=([0-9a-f]+)', ligado.get('link_ics') or '').group(1)
            pg.wait_for_timeout(6000)  # o vigia liga o servidor de campo
            ctx = b.new_context(viewport={'width': 390, 'height': 844}, device_scale_factor=2, is_mobile=True, has_touch=True)
            cel = ctx.new_page()
            parear(cel, chave)
            pendencias(cel, eid)
            historico(cel, eid)
            laudo(cel)
            modelos(cel)
            no_erp(pg, cel, iid)
            b.close()
    finally:
        servidor.terminate()
    print('\nfase16.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
