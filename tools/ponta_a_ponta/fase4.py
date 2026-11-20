# Ponta a ponta da fase 4 do acabamento (Eng CRM 2.43, docs/acabamento/fase-4.md). Cada bloco confere
# um requisito na tela, com dados fictícios, e leva o código dele ([F4-R01] … [F4-R08]) para o
# `tools/rastreio.py` achar. Sobe o CRM zerado antes (`zerar.sh`). Fotos em /tmp/claude-0/e2e8/f4-*.png.
#
# O que prepara pela API: uma empresa; uma oportunidade com o retorno vencido (atividade agendada para
# ontem), uma sem próximo passo e uma perdida; uma proposta em rascunho e uma enviada há 10 dias (a data
# do envio é recuada no banco, para cair em "sem retorno"); um contato sem resposta nas Entradas; uma
# campanha (gravada direto no banco: pela API ela pede a base da Receita importada).
import json, datetime, subprocess, sys
from playwright.sync_api import sync_playwright

CRM = 'http://127.0.0.1:8788/'
BANCO = 'eng_crm_e2e8'
F = '/tmp/claude-0/e2e8/'
hoje = datetime.date.today()
erros = []


def aba_escolhida(pg):
    """O texto da aba escolhida do molde de lista (a fase 6 trocou os selects de filtro por abas)."""
    return pg.locator('[data-molde-lista] [role=tab][aria-selected=true]').first.inner_text().strip()


def api(pg, cmd, args):
    """Chama um comando do CRM pelo servidor local (o mesmo caminho da tela)."""
    r = pg.evaluate("""async ([c, a]) => { const r = await fetch('/api/' + c, {method: 'POST',
        headers: {'content-type': 'application/json'}, body: JSON.stringify(a)}); return [r.status, await r.text()]; }""", [cmd, args])
    assert r[0] == 200, (cmd, r)
    return json.loads(r[1]) if r[1] else None


def sql(q):
    """Uma mudança direta no banco de teste (só para recuar datas)."""
    subprocess.run(['psql', '-h', '127.0.0.1', '-U', 'postgres', '-d', BANCO, '-qc', q], check=True, env={'PGPASSWORD': 'eng', 'PATH': '/usr/bin:/bin'})


def preparar(pg):
    e = api(pg, 'empresa_criar', {'dados': {'razao_social': 'Condomínio Exemplo', 'cnpj': '98765432000198', 'cidade': 'Juiz de Fora', 'uf': 'MG', 'cliente': True, 'fornecedor': False}})['id']
    serv = api(pg, 'servico_listar', {})[0]['id']
    op = lambda titulo: api(pg, 'oportunidade_criar', {'dados': {'empresa_id': e, 'titulo': titulo, 'servico_id': serv, 'valor_estimado': '1800', 'origem_comercial': 'indicacao'}})['id']
    ids = {'empresa': e, 'retorno': op('Laudo NR-13 da caldeira'), 'sem_passo': op('PMOC do bloco A'), 'perdida': op('Plano de rigging')}
    ontem = (datetime.datetime.now() - datetime.timedelta(days=1)).replace(microsecond=0).isoformat()
    api(pg, 'atividade_registrar', {'dados': {'empresa_id': e, 'oportunidade_id': ids['retorno'], 'tipo': 'ligacao', 'descricao': 'Ligar para o síndico', 'data': ontem, 'concluida': False}})
    sql(f"UPDATE oportunidade SET proxima_atividade_em = NULL WHERE id = {ids['sem_passo']}")
    api(pg, 'oportunidade_perder', {'id': ids['perdida'], 'motivo': 'preco'})
    # propostas: uma em rascunho, uma enviada há 10 dias
    for chave, oport in (('rascunho', ids['retorno']), ('enviada', ids['sem_passo'])):
        p = api(pg, 'proposta_criar', {'oportunidade_id': oport})['proposta']
        api(pg, 'proposta_item_salvar', {'id': p['id'], 'dados': {'servico_id': serv, 'descricao': 'Serviço de exemplo', 'qtd': 1, 'valor_unitario': '1800'}})
        ids[chave] = p['id']
    api(pg, 'proposta_enviar', {'id': ids['enviada']})
    sql(f"UPDATE proposta SET enviada_em = enviada_em - INTERVAL '10 day' WHERE id = {ids['enviada']}")
    sql(f"UPDATE oportunidade SET proxima_atividade_em = NULL WHERE id = {ids['sem_passo']}")
    api(pg, 'entrada_registrar', {'dados': {'canal': 'whatsapp', 'nome': 'Ana Exemplo', 'telefone': '(32) 99999-0000', 'mensagem': 'Preciso de um laudo de caldeira'}})
    # a campanha pela API pede a base da Receita importada; aqui ela entra direto no banco, sem empresas
    sql(f"""INSERT INTO campanha (id, codigo, nome, status, filtros, canais, servico_id, oferta)
        VALUES (9001, 'CMP-9001', 'Caldeiras MG', 'ativa', '{{"ufs": ["MG"]}}', '["email"]', {serv}, 'Laudo NR-13 de caldeiras')""")
    ids['campanha'] = 9001
    print('preparado:', ids)
    return ids


# ---------------------------------------------------------------- ajudas da tela
def cabecalho(pg):
    return pg.locator('header[data-ficha-cabecalho]')


def principal(pg):
    b = cabecalho(pg).locator('button.btn-primario')
    return b.inner_text().strip() if b.count() else ''


def menu(pg):
    """Abre o menu "…" e devolve os rótulos; fecha com Escape."""
    cabecalho(pg).get_by_role('button', name='Mais ações').click()
    itens = [x.strip() for x in pg.get_by_role('menuitem').all_inner_texts()]
    pg.keyboard.press('Escape')
    return itens


def etapa_atual(pg):
    return pg.locator('ol[aria-label=Etapas] li[aria-current=step] > span').first.inner_text().replace('✓', '').strip()


def abas(pg):
    import re
    return [re.sub(r'\s*\d+$', '', t.split('\n')[0].strip()) for t in pg.get_by_role('tab').all_inner_texts()]


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


# ---------------------------------------------------------------- os requisitos
def hoje_crm(pg, ids):
    """[F4-R01] uma lista só, a mais urgente no alto; [F4-R02] nenhum número repetido."""
    pg.goto(CRM + '#/')
    pg.reload()  # a página já estava no Hoje antes dos dados: carrega de novo
    lista = pg.locator('[data-precisa] li')
    lista.first.wait_for()
    textos = lista.all_inner_texts()
    tudo = '\n'.join(textos)
    for parte in ('Retorno', 'Laudo NR-13 da caldeira', 'contato sem resposta', 'Proposta sem retorno', 'Sem próximo passo: PMOC do bloco A'):
        conferir(parte in tudo, f'[F4-R01] a lista não tem "{parte}"')
    conferir('Retorno' in textos[0], f'[F4-R01] o mais urgente não está no alto: {textos[0]!r}')
    conferir(lista.first.locator('.bg-perigo').count() == 1, '[F4-R01] a primeira linha não é vermelha')
    conferir(all(lista.nth(i).locator('a.btn').count() == 1 for i in range(lista.count())), '[F4-R01] linha sem o botão da tela que resolve')
    numeros = [t.split('\n')[0].strip().lower() for t in pg.locator('[data-numeros] > button').all_inner_texts()]
    conferir(len(numeros) == 3, f'[F4-R02] números do Hoje: {numeros}')
    for repetido in ('retornos vencidos', 'sem próximo passo', 'e-mails para conferir'):
        conferir(repetido not in numeros, f'[F4-R02] o número "{repetido}" repete a lista')
    conferir(pg.get_by_text('Retornos vencidos', exact=True).count() == 0, '[F4-R02] ainda há o quadro "Retornos vencidos"')
    pg.screenshot(path=F + 'f4-1-hoje.png', full_page=True)
    lista.filter(has_text='contato sem resposta').get_by_role('link').click()
    pg.wait_for_url('**/entradas?situacao=nova')
    pg.wait_for_timeout(500)
    # desde a fase 6 (F6-R02, molde de lista) o filtro é a aba escolhida, não mais um select
    conferir(aba_escolhida(pg).startswith('Sem resposta'), '[F4-R01] as Entradas não abriram filtradas')
    print('Hoje: uma lista, a mais urgente no alto; três números sem repetir; o botão abre a lista filtrada')


def sininho_e_inicio(pg, ids):
    """[F4-R03] o sininho e a escolha da tela inicial, iguais aos do ERP."""
    pg.goto(CRM + '#/funil')
    sino = pg.locator('header').get_by_role('button', name='precisam de você')
    sino.wait_for()
    sino.click()
    caixa = pg.get_by_role('dialog', name='Precisa de você')
    conferir('Laudo NR-13 da caldeira' in caixa.inner_text(), '[F4-R03] o sininho não mostra o retorno vencido')
    pg.keyboard.press('Escape')
    pg.goto(CRM + '#/config?secao=inicio')
    pg.get_by_label('Funil').check()
    pg.goto(CRM + '#/')
    pg.reload()
    pg.wait_for_url('**#/funil', timeout=10000)
    conferir(pg.url.endswith('#/funil'), f'[F4-R03] a tela inicial Funil não abriu: {pg.url}')
    # a última oportunidade aberta
    pg.goto(CRM + f'#/oportunidades/{ids["retorno"]}')
    cabecalho(pg).wait_for()
    pg.goto(CRM + '#/config?secao=inicio')
    pg.get_by_label('A última oportunidade aberta').check()
    pg.goto(CRM + '#/')
    pg.reload()
    pg.wait_for_url(f'**#/oportunidades/{ids["retorno"]}', timeout=10000)
    pg.goto(CRM + '#/config?secao=inicio')
    pg.get_by_label('Hoje (o que precisa de você)').check()
    pg.screenshot(path=F + 'f4-2-tela-inicial.png')
    print('sininho com a lista; tela inicial Funil e última oportunidade')


def oportunidade(pg, ids):
    """[F4-R04] cabeçalho, barra com os estágios, abas; sem objeções na perdida."""
    pg.goto(CRM + f'#/oportunidades/{ids["retorno"]}')
    cab = cabecalho(pg)
    cab.wait_for()
    caminho = cab.locator('nav[aria-label=Caminho]')
    conferir(caminho.locator('a[href="#/empresas"]').count() == 1 and caminho.locator(f'a[href="#/empresas/{ids["empresa"]}"]').count() == 1, '[F4-R04] caminho sem Empresas › empresa')
    conferir(etapa_atual(pg) == 'Prospecção', f'[F4-R04] etapa atual: {etapa_atual(pg)}')
    # com o Eng ERP ligado (o `zerar.sh` liga a integração), o preço é de lá (2.44, F5-R04)
    esperada = 'Orçar no Eng ERP' if api(pg, 'integracao_ver', {})['config']['ativo'] else 'Nova proposta'
    conferir(principal(pg) == esperada, f'[F4-R04] principal: {principal(pg)}')
    conferir('Marcar como perdida' in menu(pg), '[F4-R04] o menu não tem Marcar como perdida')
    conferir(abas(pg) == ['Resumo', 'Qualificação e visita', 'Propostas', 'Atividades'], f'[F4-R04] abas {abas(pg)}')
    conferir('Ligar para o síndico' in pg.locator('[data-resumo]').inner_text(), '[F4-R04] o Resumo não mostra o próximo passo')
    # a barra muda o estágio
    pg.locator('ol[aria-label=Etapas]').get_by_role('button', name='Qualificação').click()
    pg.wait_for_function("() => document.querySelector('ol[aria-label=Etapas] li[aria-current=step]')?.innerText.includes('Qualificação')")
    pg.get_by_role('tab', name='Qualificação e visita').click()
    pg.locator('[data-objecoes]').wait_for()
    pg.screenshot(path=F + 'f4-3-oportunidade.png', full_page=True)
    pg.goto(CRM + f'#/oportunidades/{ids["perdida"]}')
    cab.wait_for()
    conferir(principal(pg) == 'Reabrir', f'[F4-R04] principal da perdida: {principal(pg)}')
    conferir(pg.locator('ol[aria-label=Etapas] li[aria-current=step]').inner_text().strip() == 'Perdida', '[F4-R04] a perdida não aparece em vermelho na barra')
    pg.get_by_role('tab', name='Qualificação e visita').click()
    pg.get_by_text('Qualificação', exact=False).first.wait_for()
    pg.wait_for_timeout(500)
    conferir(pg.locator('[data-objecoes]').count() == 0, '[F4-R04] a perdida ainda mostra as objeções')
    conferir(pg.get_by_text('Falta saber').count() == 0, '[F4-R04] a perdida ainda mostra as perguntas abertas')
    print('oportunidade: molde de ficha, barra que move, quatro abas; perdida sem objeções')


def campos_ligados(pg):
    return pg.locator('main .so-leitura :is(input, textarea, select):visible:enabled, main fieldset:not([disabled]) .input:visible:enabled').count()


def com_borda(pg):
    return pg.evaluate("""() => [...document.querySelectorAll('main .input:disabled')]
        .filter((e) => e.offsetParent && getComputedStyle(e).borderTopColor !== 'rgba(0, 0, 0, 0)').length""")


def propostas(pg, ids):
    """[F4-R05] a enviada abre só para ler; a principal muda com a situação."""
    pg.goto(CRM + f'#/propostas/{ids["rascunho"]}')
    cabecalho(pg).wait_for()
    conferir(principal(pg) == 'Enviar', f'[F4-R05] principal do rascunho: {principal(pg)}')
    conferir(etapa_atual(pg) == 'Rascunho', '[F4-R05] etapa do rascunho')
    conferir(pg.locator('main .input:visible:enabled').count() > 0, '[F4-R05] o rascunho não abre para editar')
    pg.goto(CRM + f'#/propostas/{ids["enviada"]}')
    cabecalho(pg).wait_for()
    pg.wait_for_timeout(500)
    conferir(principal(pg) == 'Registrar o aceite', f'[F4-R05] principal da enviada: {principal(pg)}')
    conferir(cabecalho(pg).get_by_role('button', name='Registrar a recusa').count() == 1, '[F4-R05] sem Registrar a recusa')
    conferir(pg.locator('main .so-leitura').count() == 1, '[F4-R05] a enviada não está em leitura')
    conferir(campos_ligados(pg) == 0, f'[F4-R05] a enviada tem {campos_ligados(pg)} campo(s) para editar')
    conferir(com_borda(pg) == 0, '[F4-R05] campo da enviada ainda com cara de campo')
    pg.screenshot(path=F + 'f4-4-proposta-enviada.png', full_page=True)
    print('proposta: rascunho edita e envia; enviada só lê, com aceite e recusa')


def empresa_e_campanha(pg, ids):
    """[F4-R06] o cabeçalho comum na empresa e na campanha; as abas e as ações continuam."""
    pg.goto(CRM + f'#/empresas/{ids["empresa"]}')
    cabecalho(pg).wait_for()
    conferir(cabecalho(pg).locator('nav[aria-label=Caminho] a[href="#/empresas"]').count() == 1, '[F4-R06] empresa sem caminho')
    conferir(principal(pg) == 'Nova oportunidade', f'[F4-R06] principal da empresa: {principal(pg)}')
    conferir('Arquivar a empresa' in menu(pg), '[F4-R06] empresa sem Arquivar no menu')
    for b in ('Editar', 'Registrar atividade'):
        conferir(cabecalho(pg).get_by_role('button', name=b).count() == 1, f'[F4-R06] empresa sem {b}')
    conferir(abas(pg) == ['Resumo', 'Raio-X', 'Contatos', 'Oportunidades', 'Propostas', 'Carteira'], f'[F4-R06] abas da empresa {abas(pg)}')
    pg.screenshot(path=F + 'f4-5-empresa.png', full_page=True)
    pg.goto(CRM + f'#/campanhas/{ids["campanha"]}')
    cabecalho(pg).wait_for()
    conferir(cabecalho(pg).locator('nav[aria-label=Caminho] a[href="#/campanhas"]').count() == 1, '[F4-R06] campanha sem caminho')
    conferir('Arquivar a campanha' in menu(pg), '[F4-R06] campanha sem Arquivar no menu')
    conferir(cabecalho(pg).get_by_role('button', name='Editar').count() == 1, '[F4-R06] campanha sem Editar')
    pg.screenshot(path=F + 'f4-6-campanha.png', full_page=True)
    print('empresa e campanha no cabeçalho comum')


def funil(pg, ids):
    """[F4-R07] o funil cabe em 1366 px, com Ganha e Perdida à vista; o próximo passo no cartão."""
    pg.goto(CRM + '#/funil')
    pg.locator('[data-funil]').wait_for()
    perdida = pg.locator('[data-soltar=perdida]').bounding_box()
    conferir(perdida and perdida['x'] + perdida['width'] <= 1366, f'[F4-R07] a área Perdida passa da tela: {perdida}')
    conferir(pg.evaluate('() => document.documentElement.scrollWidth') <= 1366, '[F4-R07] a página rola para o lado')
    passos = '\n'.join(pg.locator('[data-proximo-passo]').all_inner_texts())
    conferir('Ligar para o síndico' in passos, f'[F4-R07] o cartão não mostra o próximo passo: {passos!r}')
    conferir('Sem próximo passo' in passos, '[F4-R07] o cartão sem passo não avisa')
    pg.screenshot(path=F + 'f4-7-funil.png')
    print('funil cabe em 1366, com o próximo passo nos cartões')


def numeros(pg, ids):
    """[F4-R08] cada número de Entradas e de Resultados abre a lista dele."""
    pg.goto(CRM + '#/entradas')
    nums = pg.locator('[data-numeros] > button')
    nums.first.wait_for()
    rotulos = [t.split('\n')[0].strip().lower() for t in nums.all_inner_texts()]
    conferir(len(rotulos) == 3 and 'vendas' not in rotulos and 'custo por venda' not in rotulos, f'[F4-R08] números das Entradas: {rotulos}')
    nums.filter(has_text='Viraram oportunidade').click()
    pg.wait_for_timeout(400)
    conferir(aba_escolhida(pg).startswith('Virou oportunidade'), '[F4-R08] "Viraram oportunidade" não filtrou')
    pg.goto(CRM + '#/vendas')
    link = pg.get_by_role('link', name='Propostas enviadas')
    link.wait_for()
    for nome, alvo in (('vendas', '#/propostas?status=aceita'), ('tarefas atrasadas', '#/agenda')):
        conferir(pg.locator(f'a[href="{alvo}"]', has_text=nome).count() >= 1, f'[F4-R08] "{nome}" não abre a lista')
    link.click()
    pg.wait_for_url('**/propostas?status=enviada')
    pg.wait_for_timeout(500)
    conferir(aba_escolhida(pg).startswith('Enviadas'), '[F4-R08] Propostas não abriu filtrada')
    pg.screenshot(path=F + 'f4-8-propostas-enviadas.png')
    print('números de Entradas e Resultados abrem a lista deles')


def main():
    with sync_playwright() as p:
        nav = p.chromium.launch()
        pg = nav.new_page(viewport={'width': 1366, 'height': 900})
        falhas = []
        pg.on('pageerror', lambda e: falhas.append(str(e)))
        pg.goto(CRM)
        pg.wait_for_load_state('networkidle')
        ids = preparar(pg)
        hoje_crm(pg, ids)
        sininho_e_inicio(pg, ids)
        oportunidade(pg, ids)
        propostas(pg, ids)
        empresa_e_campanha(pg, ids)
        funil(pg, ids)
        numeros(pg, ids)
        nav.close()
    erros.extend(f'erro na página: {f}' for f in falhas)
    if erros:
        print('\nFALHAS:', *erros, sep='\n  ')
        sys.exit(1)
    print('\nfase 4: tudo conferido [F4-R01] [F4-R02] [F4-R03] [F4-R04] [F4-R05] [F4-R06] [F4-R07] [F4-R08]')


if __name__ == '__main__':
    main()
