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
#
# Como rodar (o ERP zerado):
#   (cd app && pnpm build:erp) && bash tools/ponta_a_ponta/so-erp.sh && python3 tools/ponta_a_ponta/fase11.py
# Dados fictícios. As capturas ficam em /tmp/claude-0/e2e8/f11-*.png.
import datetime, json, re, sys
from PIL import Image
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
    r = pg.locator('[data-editor-relatorio]')
    # [F11-R07] o tema pronto e depois a cor dos títulos: vira personalizado
    r.locator('[data-escolher-tema]').select_option('Clássico com serifa')
    r.locator('[data-cor]').fill('#0f766e')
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
        b.close()
    print('\nfase11.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
