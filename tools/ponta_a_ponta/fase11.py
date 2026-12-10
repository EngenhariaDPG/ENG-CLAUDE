# Ponta a ponta da fase 11 do acabamento (docs/acabamento/fase-11.md): modelos de checklist e relatório com blocos.
#   [F11-R06] Equipamentos → Modelos de checklist mostra os oito modelos prontos; "Usar este" copia e abre o modelo
#             com o aviso de conferir antes do primeiro uso.
#   [F11-R02] o modelo novo pela tela: nome, norma, pergunta de medição com a faixa, seção, referência, pergunta copiada,
#             mudança de ordem e a assinatura pedida; o tipo de equipamento escolhe o modelo; a inspeção nova começa
#             pelas perguntas dele.
#   [F11-R03] o relatório com blocos: bloco novo, subir, tirar; a prévia em PDF refaz a cada mudança.
#   [F11-R07] o tema pronto e depois a cor e o tamanho de uma parte; "Salvar como meu tema" guarda o tema do Denys.
#   [F11-R04] a biblioteca recebe o PNG; o logo do cliente entra pela ficha do cliente.
#   [F11-R05] a inspeção no tamanho de celular: a medição com o teclado de números e a faixa, o sim ou não, a foto
#             obrigatória e a assinatura com o dedo travam o "Concluir" até estarem feitas; o PDF sai pelo modelo.
#             O Eng Campo (servido de app/dist-campo) recebe o modelo, inspeciona sem rede com as assinaturas, o
#             relatório do celular leva o tema, o logo do cliente e as assinaturas, e a sincronia leva tudo ao ERP.
#
# Como rodar (o ERP zerado):
#   (cd app && pnpm build:erp && pnpm build:campo) && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase11.py
# Dados fictícios. As capturas ficam em /tmp/claude-0/e2e8/f11-*.png.
import datetime, json, re, subprocess, sys
from PIL import Image
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
CAMPO = 'http://127.0.0.1:8796/campo.html'
F = '/tmp/claude-0/e2e8/'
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


def campo(raiz, rotulo):
    """O campo de um rótulo (o Campo do kit: o rótulo e o controle no mesmo bloco)."""
    return raiz.locator(f'div:has(> span.rotulo:has-text("{rotulo}"))').locator('input, select, textarea').first


def png(caminho, cor, tamanho=(120, 60)):
    """Uma imagem PNG fictícia (um retângulo colorido)."""
    Image.new('RGB', tamanho, cor).save(caminho)
    return caminho


def dia(desvio):
    return (datetime.date.today() + datetime.timedelta(days=desvio)).isoformat()


# ------------------------------------------------------------------ ERP
def prontos(pg):
    """[F11-R06] os modelos prontos; "Usar este" copia e abre o modelo com o aviso."""
    pg.goto(ERP + '#/equipamentos/modelos')
    pg.wait_for_selector('[data-pronto]')
    conferir(pg.locator('[data-pronto]').count() == 8, '[F11-R06] não são oito modelos prontos')
    pg.locator('[data-pronto="betoneira"]').get_by_role('button', name='Usar este').click()
    pg.wait_for_url('**/#/equipamentos/modelos/*', timeout=10000)
    pg.wait_for_selector('[data-aviso-pronto]')
    conferir(pg.locator('[data-nome]').input_value() == 'Betoneira', '[F11-R06] o nome do modelo copiado não é "Betoneira"')
    # [F11-R03] a prévia em PDF abre ao lado
    pg.wait_for_selector('[data-previa] iframe', timeout=20000)
    pg.screenshot(path=F + 'f11-modelo-pronto.png', full_page=False)
    print('Modelos prontos: a betoneira copiada, com o aviso e a prévia')


def biblioteca(pg):
    """[F11-R04] a biblioteca recebe o PNG; devolve o id."""
    pg.goto(ERP + '#/equipamentos/modelos')
    pg.wait_for_selector('[data-biblioteca]')
    pg.locator('[data-por-imagem]').set_input_files(png(F + 'selo-crea.png', (31, 78, 121)))
    pg.wait_for_selector('[data-imagem]')
    i = api(pg, 'equipamento_imagem_listar')
    conferir(len(i) == 1 and i[0]['nome'] == 'selo-crea', '[F11-R04] a imagem não entrou na biblioteca')
    print('Biblioteca: o selo do CREA entrou')
    return i[0]['id']


def pergunta(pg, k):
    return pg.locator(f'[data-pergunta="{k}"]')


def modelo_novo(pg):
    """[F11-R02] [F11-R03] o modelo novo pela tela; devolve o modelo gravado."""
    pg.goto(ERP + '#/equipamentos/modelos/novo')
    pg.wait_for_selector('[data-editor-perguntas]')
    pg.locator('[data-nome]').fill('Elevador da fase 11')
    campo(pg, 'Norma').fill('ABNT NBR 16200, NR-18')
    p0 = pergunta(pg, 0)
    p0.locator('[data-texto]').fill('Tensão no painel')
    p0.locator('[data-formato]').select_option('medicao')
    p0.locator('[data-secao]').fill('Elétrica')
    p0.locator('[data-referencia]').fill('NR-10')
    p0.locator('[data-unidade]').fill('V')
    p0.locator('[data-minimo]').fill('200')
    p0.locator('[data-maximo]').fill('240')
    pg.locator('[data-acrescentar-pergunta]').click()
    p1 = pergunta(pg, 1)
    conferir(p1.locator('[data-secao]').input_value() == 'Elétrica', '[F11-R02] a pergunta nova não ficou na seção da última')
    p1.locator('[data-texto]').fill('Freio de segurança dentro da validade')
    p1.locator('[data-secao]').fill('Segurança')
    p1.locator('[data-foto-obrigatoria]').check()
    # a copiada entra embaixo; depois sobe para o primeiro lugar e vira sim ou não
    p1.get_by_role('button', name='Copiar').click()
    p2 = pergunta(pg, 2)
    p2.locator('[data-texto]').fill('Há livro de inspeção diária?')
    p2.locator('[data-formato]').select_option('sim_nao')
    p2.locator('[data-foto-obrigatoria]').uncheck()
    p2.get_by_role('button', name='Subir').click()
    p2 = pergunta(pg, 1)
    conferir(p2.locator('[data-texto]').input_value() == 'Há livro de inspeção diária?', '[F11-R02] a pergunta não subiu')
    # a assinatura pedida
    a = pg.locator('[data-assinaturas-pedidas]')
    a.get_by_role('button', name='Acrescentar assinatura').click()
    a.locator('input[aria-label="Papel de quem assina"]').last.fill('Responsável na obra')
    a.locator('input[type=checkbox]').last.check()
    relatorio(pg)
    pg.locator('[data-gravar-modelo]').click()
    pg.wait_for_url(re.compile(r'#/equipamentos/modelos/\d+$'), timeout=10000)
    pg.wait_for_timeout(800)
    m = [x for x in api(pg, 'equipamento_modelo_listar') if x['dados']['nome'] == 'Elevador da fase 11']
    conferir(len(m) == 1, '[F11-R02] o modelo novo não gravou')
    if not m:
        return None
    d = m[0]['dados']
    textos = [i['texto'] for i in d['itens']]
    conferir(textos == ['Tensão no painel', 'Há livro de inspeção diária?', 'Freio de segurança dentro da validade'],
             f'[F11-R02] a ordem das perguntas: {textos}')
    t = d['itens'][0]
    conferir((t['formato'], t['unidade'], t['minimo'], t['maximo'], t['secao'], t['referencia']) == ('medicao', 'V', 200, 240, 'Elétrica', 'NR-10'),
             f'[F11-R02] a medição gravou errado: {t}')
    conferir(d['itens'][2]['foto_obrigatoria'], '[F11-R02] a foto obrigatória não gravou')
    conferir([(x['papel'], x['obrigatoria']) for x in d['assinaturas']] == [('Responsável técnico', True), ('Responsável na obra', True)],
             f'[F11-R02] as assinaturas: {d["assinaturas"]}')
    r = d['relatorio']
    conferir((r['cor'], r['texto']['fonte'], r['titulos']['fonte']) == ('#0f766e', 'times', 'times'), f'[F11-R07] o tema: {r["cor"]}, {r["texto"]}')
    conferir((r['titulos']['cor'], r['subtitulos']['tamanho'], r['tema']) == ('#b91c1c', 14, 'Laudos da fase 11'), f'[F11-R07] as partes: {r["titulos"]}, {r["subtitulos"]}, {r["tema"]}')
    t = api(pg, 'equipamento_tema_listar')
    conferir(len(t) == 1 and t[0]['nome'] == 'Laudos da fase 11' and t[0]['dados']['titulos']['cor'] == '#b91c1c', f'[F11-R07] o tema do Denys: {t}')
    blocos = [b['bloco'] for b in r['blocos']]
    conferir(blocos[0] == 'imagens' and 'pendencias' not in blocos, f'[F11-R03] os blocos: {blocos}')
    pg.screenshot(path=F + 'f11-modelo-novo.png', full_page=True)
    print('Modelo novo: as perguntas, a assinatura e o relatório pela tela')
    return m[0]


def relatorio(pg):
    """[F11-R03] [F11-R04] o relatório: a cor, a fonte, o bloco de imagens no alto com o logo do cliente, sem pendências."""
    r = pg.locator('[data-editor-relatorio]').first
    # [F11-R07] o tema pronto e depois a cor dos títulos: vira personalizado
    r.locator('[data-escolher-tema]').select_option('Clássico com serifa')
    r.locator('[data-cor-principal]').fill('#0f766e')
    r.locator('[data-parte="titulos"] [data-cor-parte]').fill('#b91c1c')
    r.locator('[data-parte="subtitulos"] [data-tamanho]').fill('14')
    # e guarda como tema do Denys
    r.locator('[data-salvar-tema]').click()
    r.locator('[data-nome-tema]').fill('Laudos da fase 11')
    r.locator('[data-guardar-tema]').click()
    pg.wait_for_timeout(600)
    r.locator('[data-tipo-bloco-novo]').select_option('imagens')
    r.locator('[data-acrescentar-bloco]').click()
    novo = r.locator('[data-bloco="imagens"]').last
    novo.get_by_role('button', name='Acrescentar imagem').click()
    novo.locator('select[aria-label="Alinhamento"]').select_option('espalhado')
    # sobe o bloco novo até o primeiro lugar
    for _ in range(10):
        b = r.locator('[data-bloco]').first
        if b.get_attribute('data-bloco') == 'imagens':
            break
        r.locator('[data-bloco="imagens"]').last.get_by_role('button', name='Subir bloco').click()
    r.locator('[data-bloco="pendencias"]').get_by_role('button', name='Tirar').click()
    # a prévia refaz depois da mudança
    pg.wait_for_selector('[data-previa] iframe', timeout=20000)


def tipo_com_modelo(pg, modelo):
    """[F11-R02] Configurações → Inspeções: o tipo escolhe o modelo."""
    pg.goto(ERP + '#/config?secao=inspecoes')
    pg.wait_for_selector('[data-tipos]')
    pg.get_by_role('button', name='Novo tipo').click()
    t = pg.locator('[data-editar-tipo]')
    campo(t, 'Nome do tipo').fill('Elevador da fase 11')
    t.locator('[data-modelo-do-tipo]').select_option(str(modelo['id']))
    conferir(t.locator('textarea').count() == 0, '[F11-R02] com o modelo, o checklist do tipo devia sumir')
    t.get_by_role('button', name='Gravar o tipo').click()
    pg.wait_for_timeout(800)
    tipo = [x for x in api(pg, 'equipamento_tipo_listar') if x['dados']['nome'] == 'Elevador da fase 11']
    conferir(tipo and tipo[0]['dados']['modelo_id'] == modelo['id'], '[F11-R02] o tipo não gravou o modelo')
    print('Tipo: escolheu o modelo')
    return tipo[0]['id'] if tipo else None


def logo_do_cliente(pg, tipo_id):
    """[F11-R04] o logo do cliente pela ficha; o equipamento do cliente na obra. Devolve o id do equipamento."""
    c = api(pg, 'parceiro_salvar', {'dados': {'nome': 'Locadora Exemplo da Fase 11', 'cliente': True}})
    e = api(pg, 'equipamento_salvar', {'dados': {'parceiro_id': c['id'], 'tipo_id': tipo_id, 'identificacao': 'Elevador 11'}})
    o = api(pg, 'obra_salvar', {'dados': {'nome': 'Residencial Exemplo da Fase 11', 'construtora': 'Construtora Exemplo'}})
    eid = e['resumo']['id']
    api(pg, 'equipamento_levar', {'id': eid, 'ida': {'obra_id': o['resumo']['id'], 'liberacao_inicial': dia(-3)}})
    pg.goto(ERP + f'#/clientes/{c["id"]}')
    pg.wait_for_timeout(1200)
    if not pg.locator('[data-logo-cliente]').count():
        pg.get_by_role('tab', name='Equipamentos').click()
    pg.locator('[data-logo-cliente] input[type=file]').set_input_files(png(F + 'logo-cliente.png', (214, 69, 69)))
    pg.wait_for_selector('[data-logo-cliente] img', timeout=10000)
    conferir(api(pg, 'equipamento_logo_cliente_ver', {'parceiro_id': c['id']}) is not None, '[F11-R04] o logo do cliente não gravou')
    print('Cliente: o logo pela ficha')
    return eid


def assinar(cel, papel, nome):
    """[F11-R05] a assinatura com o dedo: um traço no quadro, o nome e "Guardar a assinatura"."""
    a = cel.locator(f'[data-assinatura="{papel}"]')
    a.locator('input[aria-label="Nome de quem assina"]').fill(nome)
    quadro = a.locator('canvas')
    quadro.scroll_into_view_if_needed()
    c = quadro.bounding_box()
    cel.mouse.move(c['x'] + 20, c['y'] + c['height'] / 2)
    cel.mouse.down()
    for k in range(1, 12):
        cel.mouse.move(c['x'] + 20 + k * 20, c['y'] + c['height'] / 2 + (12 if k % 2 else -12))
    cel.mouse.up()
    a.locator('[data-guardar-assinatura]').click()
    a.locator('img').wait_for(timeout=10000)


def inspecao_no_celular(b, eid):
    """[F11-R05] a inspeção no tamanho de celular, pelas perguntas do modelo; o PDF sai pelos blocos dele."""
    cel = b.new_page(viewport={'width': 390, 'height': 844}, has_touch=True)
    cel.goto(ERP + f'#/equipamentos/{eid}/inspecao')
    insp = cel.locator('[data-fazer-inspecao]')
    insp.wait_for(timeout=15000)
    conferir(insp.locator('[data-secao-inspecao]').count() == 2, '[F11-R05] as seções do modelo não aparecem')
    med = insp.locator('[data-item="1"]')
    conferir(med.locator('[data-valor]').get_attribute('inputmode') == 'decimal', '[F11-R05] a medição sem o teclado de números')
    conferir('de 200 a 240 V' in med.locator('[data-faixa]').inner_text(), '[F11-R05] a faixa aceitável não aparece')
    med.locator('[data-valor]').fill('250')
    conferir(med.get_attribute('data-resposta') == 'nao_conforme', '[F11-R05] 250 V fora da faixa devia ser não conforme')
    insp.locator('[data-item="2"] [data-valor-opcao="sim"]').click()
    freio = insp.locator('[data-item="3"]')
    freio.locator('[data-responder="conforme"]').click()
    concluir = insp.locator('[data-concluir]')
    conferir('1 foto' in concluir.inner_text() and '2 assinatura' in concluir.inner_text() and concluir.is_disabled(),
             f'[F11-R05] o "Concluir" devia esperar a foto e as assinaturas: {concluir.inner_text()}')
    freio.locator('input[type=file]').set_input_files(png(F + 'foto-freio.png', (120, 120, 120), (400, 300)))
    freio.locator('img').wait_for(timeout=10000)
    assinar(cel, 'Responsável técnico', 'Eng. Fulano de Tal')
    assinar(cel, 'Responsável na obra', 'Beltrano Exemplo')
    cel.screenshot(path=F + 'f11-inspecao-celular.png', full_page=True)
    conferir(concluir.is_enabled(), f'[F11-R05] o "Concluir" continua travado: {concluir.inner_text()}')
    concluir.click()
    cel.wait_for_url(f'**/#/equipamentos/{eid}', timeout=20000)
    i = api(cel, 'equipamento_ver', {'id': eid})['inspecoes'][0]
    completa = api(cel, 'inspecao_ver', {'id': i['id']})
    conferir([a['nome'] for a in completa['assinaturas']] == ['Eng. Fulano de Tal', 'Beltrano Exemplo'], '[F11-R05] as assinaturas não chegaram')
    conferir(completa['itens'][0]['valor'] == '250' and completa['itens'][0]['resposta'] == 'nao_conforme', '[F11-R05] a medição gravou errado')
    conferir(completa['modelo_id'] is not None, '[F11-R05] a inspeção não guardou o modelo')
    print('Inspeção no celular: medição, sim ou não, foto obrigatória e duas assinaturas com o dedo')
    cel.close()


def eng_campo(b, eid):
    """[F11-R05] o Eng Campo sem rede: o modelo veio na sincronia; a inspeção pelos formatos, com as assinaturas; o
    relatório do celular leva o tema, o logo do cliente e as assinaturas; com rede, o ERP recebe tudo."""
    pg = b.new_page()
    pg.goto(ERP)
    p = api(pg, 'campo_salvar', {'ligado': True, 'porta': 8797})
    chave = re.search(r'chave=([0-9a-f]+)', p.get('link_ics') or '')
    conferir(chave, '[F11-R05] o ERP não deu a chave do Eng Campo')
    if not chave:
        return
    pg.wait_for_timeout(6000)  # o vigia liga o servidor de campo em até 5 segundos
    ctx = b.new_context(viewport={'width': 390, 'height': 844}, is_mobile=True, has_touch=True)
    cel = ctx.new_page()
    cel.goto(CAMPO)
    cel.locator('[data-texto-qr]').fill(json.dumps({'url': 'http://127.0.0.1:8797', 'chave': chave.group(1)}))
    cel.locator('[data-parear-texto]').click()
    cel.locator('[data-inicio]').wait_for(timeout=20000)
    ir_equipamentos(cel)
    cel.locator(f'[data-equipamento="{eid}"]').wait_for(timeout=15000)
    ctx.set_offline(True)
    cel.locator(f'[data-equipamento="{eid}"]').click()
    cel.locator('[data-inspecionar]').click()
    insp = cel.locator('[data-fazer-inspecao]')
    insp.wait_for()
    insp.locator('[data-item="1"] [data-valor]').fill('220')
    insp.locator('[data-item="2"] [data-valor-opcao="nao"]').click()
    insp.locator('[data-item="3"] [data-responder="nao_se_aplica"]').click()
    assinar(cel, 'Responsável técnico', 'Eng. Fulano de Tal')
    assinar(cel, 'Responsável na obra', 'Ciclano Exemplo')
    # [F16-R04] as pendências da última visita precisam de resposta antes de concluir
    for botao in insp.locator('[data-ainda-pendente]').all():
        botao.click()
    insp.locator('[data-concluir]').click()
    cel.locator(f'[data-na-fila="{eid}"]').wait_for(timeout=10000)
    cel.locator('[data-relatorio]').first.click()
    cel.wait_for_timeout(1500)
    r = ((cel.evaluate('() => window.__campo') or {}).get('pdfs') or [{}])[0]
    conferir((r.get('layout') or {}).get('tema') == 'Laudos da fase 11', f'[F11-R05] o relatório do celular sem o tema do modelo: {(r.get("layout") or {}).get("tema")}')
    conferir([a['nome'] for a in r.get('assinaturas', [])] == ['Eng. Fulano de Tal', 'Ciclano Exemplo'], '[F11-R05] o relatório do celular sem as assinaturas')
    conferir(any(o == 'logo_cliente' for o, _ in r.get('imagens', [])), '[F11-R05] o relatório do celular sem o logo do cliente')
    conferir(r.get('itens', [{}])[0].get('valor') == '220 V (de 200 a 240 V)', f'[F11-R05] o valor no relatório do celular: {r.get("itens", [{}])[0].get("valor")}')
    ctx.set_offline(False)
    cel.locator('[data-sincronizar]').click()
    cel.wait_for_timeout(5000)
    conferir(cel.locator('[data-na-fila]').count() == 0, '[F11-R05] a fila do celular não esvaziou')
    ultima = api(pg, 'equipamento_ver', {'id': eid})['inspecoes'][0]
    i = api(pg, 'inspecao_ver', {'id': ultima['id']})
    conferir(i['resumo']['origem'] == 'celular' and len(i['assinaturas']) == 2 and i['modelo_id'] is not None,
             f'[F11-R05] a inspeção do celular chegou sem as assinaturas ou o modelo: {i["resumo"]["origem"]}, {len(i["assinaturas"])}')
    conferir(i['itens'][1]['resposta'] == 'nao_conforme', '[F11-R05] o "não" com a certa "sim" devia ser não conforme')
    print('Eng Campo: o modelo, os formatos, as assinaturas e o tema no relatório do celular; a sincronia levou tudo')
    ctx.close()
    pg.close()


def main():
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page(viewport={'width': 1500, 'height': 950})
        pg.goto(ERP)
        prontos(pg)
        biblioteca(pg)
        m = modelo_novo(pg)
        if m:
            tipo = tipo_com_modelo(pg, m)
            if tipo:
                eid = logo_do_cliente(pg, tipo)
                comeco = api(pg, 'inspecao_comecar', {'equipamento_id': eid})
                conferir([i['texto'] for i in comeco['checklist']][0] == 'Tensão no painel', '[F11-R02] a inspeção não começou pelo modelo')
                conferir(comeco['modelo']['id'] == m['id'], '[F11-R02] a inspeção não traz o modelo')
                inspecao_no_celular(b, eid)
                servidor = subprocess.Popen([sys.executable, '-m', 'http.server', '8796', '-d', 'app/dist-campo'],
                                            stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
                try:
                    eng_campo(b, eid)
                finally:
                    servidor.terminate()
        b.close()
    print('\nfase11.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
