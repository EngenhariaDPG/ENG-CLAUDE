# Ponta a ponta do ERP 1.1 (documentos, o GED) no navegador, com dados fictícios: a lista vazia,
# "Novo documento" com arquivo, a ficha e a revisão nova, o quadro Documentos do contrato (o que os
# serviços pedem e o "Anexar" do que falta), o do cliente, o card do Início, a busca, os filtros e o
# arquivamento. Sobe só o ERP (ver subir.sh); as fotos vão para /tmp/claude-0/e2e8/doc-*.png.
import json, datetime, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
hoje = datetime.date.today()
erros = []


def pdf(texto):
    """Um PDF mínimo de verdade (uma página com o texto), para o visualizador."""
    corpo = f'BT /F1 18 Tf 72 720 Td ({texto}) Tj ET'.encode()
    objs = [b'<< /Type /Catalog /Pages 2 0 R >>', b'<< /Type /Pages /Kids [3 0 R] /Count 1 >>',
            b'<< /Type /Page /Parent 2 0 R /MediaBox [0 0 612 792] /Contents 4 0 R /Resources << /Font << /F1 5 0 R >> >> >>',
            b'<< /Length %d >>\nstream\n' % len(corpo) + corpo + b'\nendstream',
            b'<< /Type /Font /Subtype /Type1 /BaseFont /Helvetica >>']
    out, pos = bytearray(b'%PDF-1.4\n'), []
    for i, o in enumerate(objs, 1):
        pos.append(len(out))
        out += b'%d 0 obj\n' % i + o + b'\nendobj\n'
    xref = len(out)
    out += b'xref\n0 %d\n0000000000 65535 f \n' % (len(objs) + 1) + b''.join(b'%010d 00000 n \n' % p for p in pos)
    out += b'trailer\n<< /Size %d /Root 1 0 R >>\nstartxref\n%d\n%%%%EOF\n' % (len(objs) + 1, xref)
    return bytes(out)


def api(pg, cmd, args):
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def preparar(pg):
    api(pg, 'empresa_salvar', {'dados': {'razao_social': 'Engenharia Exemplo Ltda'}})
    c = api(pg, 'parceiro_salvar', {'dados': {'nome': 'Condomínio Exemplo', 'cliente': True}})
    ct = api(pg, 'contrato_salvar', {'dados': {
        'parceiro_id': c['id'], 'titulo': 'Inspeção da caldeira', 'tipo': 'avulso', 'periodicidade_meses': 1,
        'inicio': hoje.isoformat(), 'fim': (hoje + datetime.timedelta(days=90)).isoformat(), 'dia_vencimento': 10,
        'aviso_dias': 30, 'indice_reajuste': 'nenhum',
        'itens': [{'descricao': 'Inspeção NR-13', 'quantidade': '1', 'preco_unitario': '1800', 'exige_art': True,
                   'documentos': [{'nome': 'Laudo NR-13', 'tipo': 'gera'}]}],
        'parcelas_avulsas': [{'descricao': 'Na entrega', 'valor': '1800', 'vencimento': hoje.isoformat()}]}})
    return c['id'], ct['id']


def arquivo(nome, texto):
    return {'name': nome, 'mimeType': 'application/pdf', 'buffer': pdf(texto)}


def novo_pela_lista(pg):
    pg.goto(ERP + '#/documentos')
    pg.get_by_text('Nenhum documento ainda').wait_for()
    pg.screenshot(path=F + 'doc-1-vazio.png')
    pg.get_by_role('button', name='Novo documento').first.click()
    dlg = pg.get_by_role('dialog')
    dlg.locator('input[list=tipos-documento]').fill('Licença, alvará ou certidão')
    dlg.locator('input[type=file]').set_input_files(arquivo('Certidao CREA 2026.pdf', 'Certidao ficticia'))
    assert dlg.locator('input[placeholder^="Ex.:"]').input_value() == 'Certidao CREA 2026', 'título do nome do arquivo'
    dlg.locator('input[placeholder^="Ex.:"]').fill('Certidão do CREA')
    dlg.locator('input[type=date]').nth(1).fill((hoje + datetime.timedelta(days=10)).isoformat())
    pg.screenshot(path=F + 'doc-2-novo.png')
    dlg.get_by_role('button', name='Anexar').click()
    pg.wait_for_url('**#/documentos/*')
    pg.get_by_text('Arquivo e revisões').wait_for()
    pg.wait_for_timeout(500)
    return int(pg.url.rsplit('/', 1)[1])


def revisao(pg, id_):
    pg.get_by_role('button', name='Ver').first.click()
    pg.get_by_role('dialog').locator('iframe').wait_for()
    pg.wait_for_timeout(800)
    pg.screenshot(path=F + 'doc-3-ver.png')
    pg.get_by_role('dialog').get_by_role('button', name='Fechar').last.click()
    pg.locator('input[placeholder="O que mudou (opcional)"]').fill('Certidão renovada')
    pg.locator('label.btn input[type=file]').set_input_files(arquivo('Certidao CREA 2026 v2.pdf', 'Certidao renovada'))
    pg.get_by_text('rev. 2').wait_for()
    pg.wait_for_timeout(500)
    pg.screenshot(path=F + 'doc-4-revisoes.png', full_page=True)
    d = api(pg, 'documento_ver', {'id': id_})
    assert [r['revisao'] for r in d['revisoes']] == [2, 1], d['revisoes']
    print('documento', d['resumo']['codigo'], 'com 2 revisões; vale:', d['resumo']['arquivo'])


def no_contrato(pg, ct):
    pg.goto(ERP + f'#/contratos/{ct}')
    pg.get_by_text('Os serviços pedem:').wait_for()
    pg.get_by_text('2 faltando').wait_for()
    quadro = pg.locator('section.card', has_text='Os serviços pedem:')
    quadro.scroll_into_view_if_needed()
    pg.screenshot(path=F + 'doc-5-contrato-falta.png', full_page=True)
    # "Anexar" na ART (o segundo pedido): já vem com o nome e o tipo
    quadro.get_by_role('button', name='Anexar', exact=True).nth(1).click()
    dlg = pg.get_by_role('dialog')
    assert dlg.locator('input[list=tipos-documento]').input_value() == 'ART'
    assert dlg.locator('input[placeholder^="Ex.:"]').input_value() == 'ART'
    dlg.locator('input[placeholder^="Ex.:"]').fill('ART 1420 da inspeção')
    dlg.locator('input[type=file]').set_input_files(arquivo('ART 1420.pdf', 'ART ficticia 1420'))
    dlg.get_by_role('button', name='Anexar').click()
    pg.get_by_text('1 faltando').wait_for()
    pg.wait_for_timeout(500)
    quadro.scroll_into_view_if_needed()
    pg.screenshot(path=F + 'doc-6-contrato-art.png', full_page=True)
    print('contrato: ART anexada pelo quadro, falta o Laudo NR-13')


def tipo_escrito(pg):
    # 1.3: o tipo é escrito ("nesse caso era um boleto") e passa a aparecer na lista e no filtro
    pg.goto(ERP + '#/documentos')
    pg.get_by_role('button', name='Novo documento').first.click()
    dlg = pg.get_by_role('dialog')
    dlg.locator('input[list=tipos-documento]').fill('Boleto')
    dlg.locator('input[placeholder^="Ex.:"]').fill('Boleto da parcela 1')
    dlg.get_by_role('button', name='Cadastrar').click()
    pg.wait_for_url('**#/documentos/*')
    pg.goto(ERP + '#/documentos')
    pg.get_by_label('Tipo').select_option('Boleto')
    pg.get_by_text('Boleto da parcela 1').wait_for()
    pg.screenshot(path=F + 'doc-9-boleto.png')
    print('tipo escrito: Boleto cadastrado e no filtro')


def lista_inicio_e_arquivar(pg, cliente, id_):
    pg.goto(ERP + f'#/clientes/{cliente}')
    # 1.5 (F3-R04): os documentos do cliente ficam na aba Documentos da ficha
    pg.get_by_role('tab', name='Documentos').click()
    pg.get_by_text('ART 1420 da inspeção').wait_for()
    pg.goto(ERP + '#/')
    pg.get_by_text('Certidão do CREA').wait_for()
    pg.screenshot(path=F + 'doc-7-inicio.png', full_page=True)
    pg.goto(ERP + '#/documentos')
    pg.get_by_text('ART 1420 da inspeção').wait_for()
    pg.screenshot(path=F + 'doc-8-lista.png')
    pg.locator('input[placeholder^="Buscar por título"]').fill('crea')
    pg.wait_for_timeout(900)
    assert pg.locator('table.tabela tbody tr').count() == 1
    pg.locator('input[placeholder^="Buscar por título"]').fill('')
    pg.get_by_role('tab', name='Vencem em 30 dias').click() if pg.get_by_role('tab').count() else pg.get_by_role('button', name='Vencem em 30 dias').click()
    pg.wait_for_timeout(900)
    assert pg.locator('table.tabela tbody tr').count() == 1, 'só a certidão vence'
    pg.goto(ERP + f'#/documentos/{id_}')
    pg.get_by_role('button', name='Arquivar').click()
    pg.get_by_role('dialog').get_by_role('button', name='Arquivar').click()
    pg.get_by_text('arquivado', exact=True).wait_for()
    p = api(pg, 'documento_painel', {})
    assert p['vencendo'] == 0, p
    print('lista, busca, filtro, Início e arquivar: ok')


with sync_playwright() as p:
    b = p.chromium.launch()
    pg = b.new_page(viewport={'width': 1366, 'height': 900})
    pg.on('pageerror', lambda e: erros.append(pg.url + ' ' + str(e)))
    pg.goto(ERP); pg.wait_for_timeout(3000)
    cliente, ct = preparar(pg)
    id_ = novo_pela_lista(pg)
    revisao(pg, id_)
    no_contrato(pg, ct)
    lista_inicio_e_arquivar(pg, cliente, id_)
    tipo_escrito(pg)
    print('erros de página:', erros)
    b.close()
    sys.exit(1 if erros else 0)
