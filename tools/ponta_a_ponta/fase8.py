# Ponta a ponta da fase 8 do acabamento (docs/acabamento/fase-8.md): inspeção de equipamentos em obra.
#   [F8-R09] Configurações → Inspeções: um tipo novo com campo próprio e checklist modelo; o aviso.
#   [F8-R01] o equipamento da locadora pela janela curta; levar a uma obra com a liberação inicial.
#   [F8-R03] o calendário mostra a atrasada hoje, em vermelho; o clique abre o equipamento; o Hoje avisa.
#   [F8-R04] a inspeção numa tela do tamanho de um celular: responder, anotar, foto, acrescentar, mudar
#            de ordem e tirar item.
#   [F8-R05] a pendência volta na inspeção seguinte e fecha com "Corrigido".
#   [F8-R08] a ficha do equipamento lista as inspeções, mostra as fotos e abre o relatório em PDF.
#   [F8-R10] o calendário das inspeções em iCalendar (.ics), para o Mitra assinar.
#   [F8-R06] [F8-R07] o Eng Campo (a casca do celular, servida de app/dist-campo) pareia pelo texto do QR,
#            faz a inspeção sem rede, monta o relatório e abre o compartilhar; sem rede a sincronia falha
#            e a fila fica; com rede, a inspeção chega ao ERP uma vez só, com a origem "celular". E pareia
#            pela câmera (falsa, do Chromium), lendo o código QR de verdade da tela do ERP.
#            (O PDF de verdade é desenhado pelo Rust no aparelho: `pdf/testes.rs` e o APK.)
#   [F8-R14] o manual anexado no ERP vai para o celular e abre sem rede; a foto anexada no celular vira
#            documento do equipamento no ERP.
#   [F8-R11] sem rede, o celular cria a obra, o cliente e o equipamento novos, com a liberação, e inspeciona.
#   [F8-R12] sem rede, o celular corrige a obra de um equipamento do ERP.
#   [F8-R13] a sincronia só guarda; "Vindos do celular" no ERP mostra e "Aceitar tudo" grava; o celular
#            sincroniza de novo e mostra o equipamento com o código do ERP.
#
# Como rodar (o ERP zerado):
#   (cd app && pnpm build:campo) && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase8.py
# Dados fictícios.
import datetime, json, re, subprocess, sys
from PIL import Image
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
FOTO = F + 'foto-f8.jpg'
erros = []


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)

def ir_equipamentos(cel):
    """Fase 15: o Eng Campo abre na tela de ícones; a lista dos equipamentos fica no ícone Equipamentos."""
    cel.locator('[data-ir-inicio]').click()
    cel.locator('[data-icone="equipamentos"]').click()
    cel.locator('[data-lista]').wait_for(timeout=15000)



def api(pg, cmd, args=None):
    """Chama um comando do ERP aberto na página (o mesmo caminho da tela)."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args or {}])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def dia(desvio):
    return (datetime.date.today() + datetime.timedelta(days=desvio)).isoformat()


def campo(raiz, rotulo):
    """O campo de um rótulo (o Campo do kit: o rótulo e o controle no mesmo bloco)."""
    return raiz.locator(f'div:has(> span.rotulo:has-text("{rotulo}"))').locator('input, select, textarea').first


def config_inspecoes(pg):
    """[F8-R09] um tipo novo pela tela, com um campo de escolha e dois itens no checklist modelo."""
    pg.goto(ERP + '#/config?secao=inspecoes')
    c = pg.locator('[data-config-inspecoes]')
    c.wait_for()
    conferir(campo(c, 'Avisar quantos dias antes').input_value() == '7', '[F8-R09] o aviso padrão não é 7 dias')
    c.get_by_role('button', name='Novo tipo').click()
    t = pg.locator('[data-editar-tipo]')
    campo(t, 'Nome do tipo').fill('Balancim da fase 8')
    t.get_by_role('button', name='Acrescentar campo').click()
    t.locator('[data-campo-proprio="0"] input').first.fill('Acionamento')
    t.locator('[data-campo-proprio="0"] select').select_option('escolha')
    t.locator('[data-campo-proprio="0"] input[aria-label="Opções"]').fill('Manual, Elétrico')
    campo(t, 'Checklist do tipo').fill('Cabo de aço sem fios partidos\nTrava-quedas funcionando')
    pg.screenshot(path=F + 'f8-1-config.png')
    t.get_by_role('button', name='Gravar o tipo').click()
    pg.wait_for_timeout(800)
    tipos = {x['dados']['nome']: x for x in api(pg, 'equipamento_tipo_listar')}
    b = tipos.get('Balancim da fase 8')
    conferir(b and b['dados']['campos'][0]['opcoes'] == ['Manual', 'Elétrico'], '[F8-R09] o campo de escolha não gravou')
    conferir(b and len(b['dados']['checklist']) == 2, '[F8-R09] o checklist modelo não gravou')
    print('Configurações: o tipo novo com campo próprio e checklist modelo')


def equipamento_na_obra(pg):
    """[F8-R01] a locadora e a obra pela API; o equipamento pela janela curta; levar à obra há 40 dias."""
    loc = api(pg, 'parceiro_salvar', {'dados': {'nome': 'Locadora Exemplo da Fase 8', 'cliente': True}})
    obra = api(pg, 'obra_salvar', {'dados': {'nome': 'Residencial Exemplo, torre B', 'construtora': 'Construtora Exemplo'}})
    pg.goto(ERP + '#/equipamentos')
    pg.get_by_role('button', name='Novo equipamento').first.click()
    m = pg.locator('[role=dialog]')
    pg.wait_for_timeout(600)
    campo(m, 'Cliente').select_option(label='Locadora Exemplo da Fase 8')
    campo(m, 'Tipo').select_option(label='Elevador cremalheira')
    campo(m, 'Como chamar').fill('Elevador 3')
    m.get_by_role('button', name='Criar o equipamento').click()
    pg.wait_for_url('**/#/equipamentos/*', timeout=10000)
    eid = int(pg.url.rsplit('/', 1)[1])
    api(pg, 'equipamento_levar', {'id': eid, 'ida': {'obra_id': obra['resumo']['id'], 'liberacao_inicial': dia(-40)}})
    e = api(pg, 'equipamento_ver', {'id': eid})
    conferir(e['resumo']['parceiro_id'] == loc['id'], '[F8-R01] o equipamento não é da locadora')
    conferir(e['resumo']['situacao'] == 'atrasada', '[F8-R01] liberado há 40 dias, a cada mês, devia estar atrasado')
    print('Equipamento: criado pela janela curta e levado à obra')
    return eid


def calendario_e_hoje(pg, eid):
    """[F8-R03] a atrasada aparece hoje no calendário; o clique abre a ficha; o Hoje avisa."""
    pg.goto(ERP + '#/equipamentos/calendario')
    ev = pg.locator(f'[data-dia="{dia(0)}"] [data-evento="atrasada"]')
    ev.first.wait_for(timeout=10000)
    conferir('vermelho' in (ev.first.get_attribute('class') or '') or 'perigo' in (ev.first.get_attribute('class') or ''), '[F8-R03] a atrasada não está em vermelho')
    pg.screenshot(path=F + 'f8-2-calendario.png')
    ev.first.click()
    pg.wait_for_timeout(600)
    conferir(pg.url.endswith(f'/equipamentos/{eid}'), f'[F8-R03] o clique não abriu o equipamento ({pg.url})')
    pg.goto(ERP)
    pg.wait_for_timeout(1500)
    conferir(pg.get_by_text('Inspeção atrasada: Elevador 3').count() > 0, '[F8-R03] o Hoje não avisa a inspeção atrasada')
    print('Calendário e Hoje: a atrasada aparece e abre o equipamento')


def responder_tudo(insp, resposta='conforme'):
    for b in insp.locator(f'[data-item] [data-responder="{resposta}"]').all():
        b.click()


def primeira_inspecao(cel, eid):
    """[F8-R04] no tamanho de um celular: não conforme com nota e foto, acrescentar, subir e tirar item."""
    cel.goto(ERP + f'#/equipamentos/{eid}/inspecao')
    insp = cel.locator('[data-fazer-inspecao]')
    insp.wait_for(timeout=15000)
    n = insp.locator('[data-item]').count()
    conferir(n >= 5, f'[F8-R04] o checklist não veio do modelo do tipo ({n})')
    responder_tudo(insp)
    item1 = insp.locator('[data-item="1"]')
    item1.locator('[data-responder="nao_conforme"]').click()
    item1.locator('textarea[aria-label="Observação"]').fill('Cremalheira sem graxa: pedir lubrificação à construtora')
    item1.locator('input[type=file]').set_input_files(FOTO)
    cel.wait_for_timeout(1500)
    conferir(item1.locator('img').count() == 1, '[F8-R04] a foto não entrou no item')
    insp.locator('[data-acrescentar-item]').click()
    ultimo = insp.locator('[data-item]').last
    ultimo.locator('textarea[aria-label="O que verificar"]').fill('Item novo da fase 8')
    ultimo.locator('[data-responder="nao_se_aplica"]').click()
    ultimo.get_by_role('button', name='Subir o item').click()
    insp.locator('[data-item="2"]').get_by_role('button', name='Tirar').click()
    cel.screenshot(path=F + 'f8-3-inspecao-celular.png', full_page=True)
    insp.locator('[data-concluir]').click()
    cel.wait_for_url(f'**/#/equipamentos/{eid}', timeout=20000)
    e = api(cel, 'equipamento_ver', {'id': eid})
    textos = [c['texto'] for c in e['checklist']]
    conferir(textos[-2] == 'Item novo da fase 8', f'[F8-R04] o item novo não subiu ({textos[-3:]})')
    conferir(len(textos) == n, f'[F8-R04] acrescentar um e tirar um devia manter {n} itens ({len(textos)})')
    conferir([p['texto'] for p in e['pendencias'] if p['aberta']] != [], '[F8-R05] o não conforme não abriu pendência')
    print('Inspeção no celular: respondeu, anotou, fotografou, acrescentou, subiu e tirou')


def segunda_inspecao(cel, eid):
    """[F8-R05] a pendência volta no começo da seguinte e fecha com "Corrigido"."""
    cel.goto(ERP + f'#/equipamentos/{eid}/inspecao')
    insp = cel.locator('[data-fazer-inspecao]')
    insp.wait_for(timeout=15000)
    pend = insp.locator('[data-pendencia]')
    conferir(pend.count() == 1, '[F8-R05] a pendência não voltou na inspeção seguinte')
    pend.first.locator('[data-corrigido]').click()
    responder_tudo(insp)
    insp.locator('[data-concluir]').click()
    cel.wait_for_url(f'**/#/equipamentos/{eid}', timeout=20000)
    e = api(cel, 'equipamento_ver', {'id': eid})
    conferir(not [p for p in e['pendencias'] if p['aberta']], '[F8-R05] "Corrigido" não fechou a pendência')
    print('Segunda inspeção: a pendência voltou e foi corrigida')


def ficha_com_inspecoes(pg, eid):
    """[F8-R08] a aba Inspeções: as duas, a foto na inspeção e o relatório em PDF nos documentos."""
    pg.goto(ERP + f'#/equipamentos/{eid}')
    pg.get_by_role('tab', name='Inspeções').click()
    linhas = pg.locator('[data-inspecoes] tbody tr')
    linhas.first.wait_for()
    conferir(linhas.count() == 2, f'[F8-R08] a ficha não lista as duas inspeções ({linhas.count()})')
    linhas.last.click()
    v = pg.locator('[data-ver-inspecao]')
    v.wait_for()
    pg.wait_for_timeout(1200)
    conferir(v.locator('img').count() >= 1, '[F8-R08] a foto da inspeção não aparece')
    pg.screenshot(path=F + 'f8-4-ver-inspecao.png')
    pg.get_by_role('button', name='Abrir o relatório em PDF').click()
    pg.wait_for_url('**/#/documentos/*', timeout=10000)
    doc = api(pg, 'documento_ver', {'id': int(pg.url.rsplit('/', 1)[1])})
    conferir(doc['resumo']['dados']['tipo'] == 'relatorio', '[F8-R08] o documento não é o relatório')
    print('Ficha: as inspeções, a foto e o relatório em PDF nos documentos da locadora')


def calendario_ics(pg):
    """[F8-R10] o calendário em iCalendar (o Mitra e outros calendários assinam): as feitas e os prazos."""
    ics = api(pg, 'inspecao_ics')
    conferir(ics.startswith('BEGIN:VCALENDAR'), '[F8-R10] o .ics não é um calendário')
    conferir(ics.count('BEGIN:VEVENT') >= 3, '[F8-R10] o .ics não tem as duas feitas e o próximo prazo')
    conferir('Elevador 3' in ics.replace('\r\n ', ''), '[F8-R10] o equipamento não está no .ics')
    print('Calendário .ics: as inspeções feitas e os prazos')


CAMPO = 'http://127.0.0.1:8796/campo.html'


def eng_campo(b, eid):
    """[F8-R06] [F8-R07] o Eng Campo no navegador, do tamanho de um celular, com e sem rede."""
    pg = b.new_page()
    pg.goto(ERP)
    p = api(pg, 'campo_salvar', {'ligado': True, 'porta': 8797})
    chave = re.search(r'chave=([0-9a-f]+)', p.get('link_ics') or '')
    conferir(chave, '[F8-R07] o ERP não deu o link com a chave (sem rede no computador?)')
    if not chave:
        return
    qr = json.dumps({'url': 'http://127.0.0.1:8797', 'chave': chave.group(1)})
    pg.wait_for_timeout(6000)  # o vigia liga o servidor de campo em até 5 segundos
    ctx = b.new_context(viewport={'width': 390, 'height': 844}, device_scale_factor=2, is_mobile=True, has_touch=True)
    cel = ctx.new_page()
    cel.goto(CAMPO)
    # o ERP fora do alcance (porta errada): o erro fica na tela, com o que conferir e o "Tentar de novo"
    cel.locator('[data-texto-qr]').fill(json.dumps({'url': 'http://127.0.0.1:1', 'chave': chave.group(1)}))
    cel.locator('[data-parear-texto]').click()
    erro = cel.locator('[data-erro-pareamento]')
    erro.wait_for(timeout=25000)
    conferir('Firewall do Windows' in erro.inner_text() and erro.locator('[data-tentar-de-novo]').count() == 1,
             '[F8-R07] o erro do pareamento não ficou na tela com o que conferir')
    cel.screenshot(path=F + 'f8-5-campo-erro-pareamento.png')
    cel.locator('[data-texto-qr]').fill(qr)
    cel.locator('[data-parear-texto]').click()
    cel.locator('[data-inicio]').wait_for(timeout=20000)
    ir_equipamentos(cel)
    cel.locator(f'[data-equipamento="{eid}"]').wait_for(timeout=15000)
    cel.screenshot(path=F + 'f8-5-campo-lista.png')
    # sem rede: a inspeção inteira no aparelho
    ctx.set_offline(True)
    cel.locator(f'[data-equipamento="{eid}"]').click()
    cel.locator('[data-inspecionar]').click()
    insp = cel.locator('[data-fazer-inspecao]')
    insp.wait_for()
    responder_tudo(insp)
    item1 = insp.locator('[data-item="1"]')
    item1.locator('[data-responder="nao_conforme"]').click()
    item1.locator('textarea[aria-label="Observação"]').fill('Feito no celular, sem rede')
    item1.locator('input[type=file]').set_input_files(FOTO)
    cel.wait_for_timeout(1200)
    insp.locator('[data-concluir]').click()
    cel.locator(f'[data-na-fila="{eid}"]').wait_for(timeout=10000)
    cel.locator('[data-relatorio]').first.click()
    cel.wait_for_timeout(1500)
    anot = cel.evaluate('() => window.__campo')
    r = (anot or {}).get('pdfs', [{}])[0]
    conferir(len(r.get('itens', [])) >= 5 and len(r['itens'][0]['fotos']) == 1, '[F8-R06] o relatório do celular não tem os itens e a foto')
    conferir(any('Locadora' == l[0] for l in r.get('ficha', [])), '[F8-R06] o relatório não tem a locadora')
    conferir(len(r.get('novas', [])) == 1, '[F8-R06] o relatório não tem a pendência nova')
    conferir(len((anot or {}).get('compartilhados', [])) == 1, '[F8-R06] o compartilhar não abriu')
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_timeout(2500)
    conferir(cel.locator('[data-na-fila]').count() == 1, '[F8-R07] sem rede, a fila devia ficar')
    cel.screenshot(path=F + 'f8-6-campo-fila.png')
    # de volta ao Wi-Fi: a sincronia manda e o ERP recebe uma vez só
    ctx.set_offline(False)
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_timeout(5000)
    fila = cel.locator('[data-na-fila]')
    conferir(fila.count() == 0, f"[F8-R07] a fila não esvaziou com a rede ({fila.all_inner_texts()})")
    insps = api(pg, 'inspecao_listar', {'equipamento_id': eid})
    conferir(len(insps) == 3 and insps[0]['origem'] == 'celular', f'[F8-R07] a inspeção do celular não chegou ({len(insps)})')
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_timeout(2500)
    conferir(len(api(pg, 'inspecao_listar', {'equipamento_id': eid})) == 3, '[F8-R07] sincronizar de novo duplicou')
    ctx.close()
    print('Eng Campo: pareou, inspecionou sem rede, relatório e compartilhar; a sincronia mandou uma vez só')


def campo_pela_camera(p, pg, eid):
    """[F8-R07] "Ler o código QR": a câmera (falsa, do Chromium) mostra o QR da tela do ERP e o Eng Campo pareia.

    O QR é o de verdade (Configurações → Eng Campo, com o IP da rede deste computador); vira um vídeo .y4m
    que o Chromium usa como câmera. É a mesma leitura do celular (`leitorQr.ts`: getUserMedia e jsQR).
    """
    svg = (api(pg, 'campo_ver') or {}).get('qr_svg')
    conferir(svg, '[F8-R07] o ERP não mostrou o código QR (sem rede no computador?)')
    if not svg:
        return
    foto = pg.context.browser.new_page(viewport={'width': 640, 'height': 480})
    foto.set_content('<body style="margin:0;background:#fff;display:grid;place-items:center;height:480px">'
                     f'<div style="width:400px;height:400px">{svg}</div></body>')
    foto.locator('svg').evaluate("s => { s.setAttribute('width', '400'); s.setAttribute('height', '400'); }")
    foto.screenshot(path=F + 'f8-qr.png')
    foto.close()
    subprocess.run(['ffmpeg', '-loglevel', 'error', '-y', '-loop', '1', '-i', F + 'f8-qr.png', '-t', '2', '-r', '10',
                    '-pix_fmt', 'yuv420p', F + 'f8-qr.y4m'], check=True)
    b = p.chromium.launch(args=['--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream',
                                f'--use-file-for-fake-video-capture={F}f8-qr.y4m'])
    try:
        ctx = b.new_context(viewport={'width': 390, 'height': 844}, is_mobile=True, has_touch=True)
        cel = ctx.new_page()
        cel.goto(CAMPO)
        cel.locator('[data-ler-qr]').click()
        cel.locator('[data-inicio]').wait_for(timeout=20000)
        ir_equipamentos(cel)
        cel.locator(f'[data-equipamento="{eid}"]').wait_for(timeout=20000)
        conferir(cel.locator('[data-leitura-qr]').count() == 0, '[F8-R07] a tela da câmera não fechou depois de ler')
    finally:
        b.close()
    # o Cancelar fecha a câmera e volta sem erro (a câmera falsa padrão: um desenho sem código QR)
    b = p.chromium.launch(args=['--use-fake-device-for-media-stream', '--use-fake-ui-for-media-stream'])
    try:
        cel = b.new_page(viewport={'width': 390, 'height': 844})
        cel.goto(CAMPO)
        cel.locator('[data-ler-qr]').click()
        cel.get_by_text('Aponte para o código QR').wait_for()
        cel.locator('[data-cancelar-leitura]').click()
        cel.wait_for_timeout(300)
        conferir(cel.locator('[data-leitura-qr]').count() == 0 and cel.locator('[data-erro-pareamento]').count() == 0,
                 '[F8-R07] o Cancelar da câmera não voltou limpo')
    finally:
        b.close()
    print('Eng Campo pela câmera: leu o código QR do ERP e pareou; o Cancelar fecha a câmera')


def parear_texto(b, pg):
    """Um celular novo (contexto do navegador do tamanho de um celular) pareado pelo texto do QR."""
    chave = re.search(r'chave=([0-9a-f]+)', api(pg, 'campo_ver').get('link_ics') or '').group(1)
    ctx = b.new_context(viewport={'width': 390, 'height': 844}, device_scale_factor=2, is_mobile=True, has_touch=True)
    cel = ctx.new_page()
    cel.goto(CAMPO)
    cel.locator('[data-texto-qr]').fill(json.dumps({'url': 'http://127.0.0.1:8797', 'chave': chave}))
    cel.locator('[data-parear-texto]').click()
    cel.locator('[data-inicio]').wait_for(timeout=15000)
    ir_equipamentos(cel)
    return ctx, cel


def campo_na_rua(cel, eid):
    """[F8-R11] [F8-R12] [F8-R14] sem rede: a obra, o cliente e o equipamento novos, a inspeção, a correção e o anexo."""
    cel.locator('[data-novo-equipamento-abrir]').click()
    f = cel.locator('[data-novo-equipamento]')
    f.locator('[data-cliente]').select_option('novo')
    f.locator('[data-cliente-novo]').fill('Locadora da Rua Exemplo')
    f.locator('[data-identificacao]').fill('Elevador da rua')
    f.locator('[data-campo-equipamento="numero_serie"]').fill('SN-RUA-1')
    f.locator('[data-obra-escolha]').select_option('nova')
    f.locator('[data-obra-nome]').fill('Obra da rua Exemplo')
    f.locator('[data-obra="construtora"]').fill('Construtora da Rua Exemplo')
    cel.screenshot(path=F + 'f8-8-campo-novo-equipamento.png', full_page=True)
    f.locator('[data-salvar-equipamento]').click()
    ficha = cel.locator('[data-ficha-equipamento]')
    ficha.wait_for()
    conferir('Obra da rua Exemplo' in ficha.inner_text(), '[F8-R11] a ficha do equipamento novo não mostra a obra nova')
    cel.locator('[data-inspecionar]').click()
    insp = cel.locator('[data-fazer-inspecao]')
    insp.wait_for()
    responder_tudo(insp)
    insp.locator('[data-concluir]').click()
    cel.locator('[data-fila]').wait_for(timeout=10000)
    # a correção da obra de um equipamento do ERP e uma foto anexada a ele
    ir_equipamentos(cel)
    cel.locator(f'[data-equipamento="{eid}"]').click()
    cel.locator('[data-abrir-obra]').click()
    cel.locator('[data-obra="contato_nome"]').fill('Encarregado Exemplo')
    cel.locator('[data-salvar-obra]').click()
    cel.locator('[data-abrir-anexo]').click()
    cel.locator('[data-anexo-tipo]').select_option('foto')
    cel.locator('[data-anexo-titulo]').fill('Foto da placa')
    cel.locator('[data-anexo-arquivo]').set_input_files(FOTO)
    cel.locator('[data-salvar-anexo]').click()
    cel.locator('[data-anexo-local]').wait_for()
    cel.screenshot(path=F + 'f8-9-campo-ficha.png', full_page=True)


def campo_autonomia(b, pg, eid):
    """[F8-R11] a [F8-R14] o celular cria e muda na rua; o ERP importa depois de o RT aceitar."""
    manual = 'data:application/pdf;base64,JVBERi0xLjQKJSVFT0YK'
    api(pg, 'documento_anexar', {'dados': {'tipo': 'manual', 'titulo': 'Manual do fabricante', 'alvo': 'equipamento', 'alvo_id': eid},
                                 'arquivo': {'nome': 'manual.pdf', 'conteudo': manual}})
    ctx, cel = parear_texto(b, pg)
    cel.locator(f'[data-equipamento="{eid}"]').click()
    arquivo = cel.locator('[data-arquivo]', has_text='Manual do fabricante')
    arquivo.wait_for()
    ctx.set_offline(True)
    arquivo.click()
    cel.wait_for_timeout(500)
    abertos = (cel.evaluate('() => window.__campo') or {}).get('abertos', [])
    conferir(abertos and abertos[0]['nome'] == 'manual.pdf', f'[F8-R14] o manual não abriu sem rede ({abertos})')
    ir_equipamentos(cel)
    campo_na_rua(cel, eid)
    conferir(cel.locator('[data-ir-fila]').inner_text().strip() == 'Para enviar (7)', f"[F8-R13] a fila não tem as 7 coisas ({cel.locator('[data-ir-fila]').inner_text()})")
    ctx.set_offline(False)
    cel.locator('[data-ir-fila]').click()
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_timeout(5000)
    conferir(cel.locator('[data-mudanca-na-fila]').count() == 7 and 'esperando a importação' in cel.locator('[data-fila]').inner_text(),
             '[F8-R13] as mudanças enviadas não ficaram esperando a importação')
    conferir(not api(pg, 'equipamento_listar', {'busca': 'SN-RUA-1'}), '[F8-R13] a sincronia gravou antes de o RT aceitar')
    vindos_do_celular(pg, eid)
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_timeout(5000)
    conferir(cel.locator('[data-mudanca-na-fila]').count() == 0, '[F8-R13] o celular não limpou as mudanças aceitas')
    ir_equipamentos(cel)
    conferir('Elevador da rua' in cel.locator('[data-lista]').inner_text(), '[F8-R11] o equipamento novo sumiu do celular depois da importação')
    cel.screenshot(path=F + 'f8-11-campo-depois.png', full_page=True)
    ctx.close()
    print('Eng Campo na rua: obra, cliente e equipamento novos, inspeção, correção e anexo; o ERP importou depois do aceite')


def vindos_do_celular(pg, eid):
    """[F8-R13] a lista "Vindos do celular": o Hoje avisa, "Aceitar tudo" grava tudo com a inspeção e o anexo."""
    pg.goto(ERP + '#/equipamentos/do-celular')
    lista = pg.locator('[data-vindos]')
    lista.wait_for()
    conferir(lista.locator('tbody tr').count() == 7, f"[F8-R13] a lista não tem as 7 mudanças ({lista.locator('tbody tr').count()})")
    pg.screenshot(path=F + 'f8-10-vindos-do-celular.png', full_page=True)
    pg.locator('[data-aceitar-tudo]').click()
    pg.wait_for_timeout(2500)
    conferir(lista.count() == 0 or lista.locator('tbody tr').count() == 0, '[F8-R13] sobrou mudança esperando depois do "Aceitar tudo"')
    novo = api(pg, 'equipamento_listar', {'busca': 'SN-RUA-1'})
    conferir(novo and novo[0]['obra_nome'] == 'Obra da rua Exemplo' and novo[0]['ultima_inspecao'] == dia(0),
             f'[F8-R11] o equipamento novo não entrou com a obra e a inspeção ({novo})')
    conferir(novo and novo[0]['parceiro_nome'] == 'Locadora da Rua Exemplo', '[F8-R11] o cliente novo não entrou')
    docs = api(pg, 'documento_listar', {'alvo': 'equipamento', 'alvo_id': eid})
    conferir(any(d['dados']['titulo'] == 'Foto da placa' for d in docs), '[F8-R14] a foto do celular não virou documento do equipamento')
    obra = api(pg, 'equipamento_ver', {'id': eid})['resumo']['obra_id']
    conferir(api(pg, 'obra_ver', {'id': obra})['resumo']['dados']['contato_nome'] == 'Encarregado Exemplo', '[F8-R12] a correção da obra não entrou')


def main():
    Image.new('RGB', (64, 48), (200, 80, 40)).save(FOTO, 'JPEG')
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page(viewport={'width': 1366, 'height': 768})
        cel = b.new_page(viewport={'width': 390, 'height': 844}, device_scale_factor=2, is_mobile=True, has_touch=True)
        pg.goto(ERP)
        pg.wait_for_timeout(1500)
        config_inspecoes(pg)
        eid = equipamento_na_obra(pg)
        calendario_e_hoje(pg, eid)
        primeira_inspecao(cel, eid)
        segunda_inspecao(cel, eid)
        ficha_com_inspecoes(pg, eid)
        calendario_ics(pg)
        servidor = subprocess.Popen([sys.executable, '-m', 'http.server', '8796', '-d', 'app/dist-campo'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
        try:
            eng_campo(b, eid)
            campo_pela_camera(p, pg, eid)
            campo_autonomia(b, pg, eid)
        finally:
            servidor.terminate()
        b.close()
    if erros:
        print('FALHAS:', *erros, sep='\n  ')
        sys.exit(1)
    print('fase 8: tudo conferido [F8-R01] [F8-R03] [F8-R04] [F8-R05] [F8-R06] [F8-R07] [F8-R08] [F8-R09] [F8-R10] '
          '[F8-R11] [F8-R12] [F8-R13] [F8-R14]')


if __name__ == '__main__':
    main()
