# Ponta a ponta da fase 7 do acabamento (docs/acabamento/fase-7.md): o assistente da primeira abertura.
#   [F7-R05] no Eng ERP: abre sozinho na primeira abertura; pede a empresa, o custo da hora, o catálogo
#            (pelos modelos), os clientes e a tela inicial; dá para pular e refazer pela engrenagem; com a
#            integração ligada, a empresa vem com os dados do Eng CRM.
#   [F7-R06] no Eng CRM: o mesmo molde; o escritório, o catálogo, o e-mail e a IA local (os dois últimos
#            opcionais); dá para pular e refazer pela engrenagem.
# Os instaladores (F7-R01 a F7-R04) têm o deles: `instaladores.py`. A abertura (F7-R07), o teste do front.
#
# Como rodar (os dois zerados; o subir.sh marca a primeira abertura como feita, e este teste desmarca):
#   bash tools/ponta_a_ponta/zerar.sh && python3 tools/ponta_a_ponta/fase7.py
# Dados fictícios.
import json, sys
from playwright.sync_api import sync_playwright

ERP = 'http://127.0.0.1:8799/'
CRM = 'http://127.0.0.1:8788/'
F = '/tmp/claude-0/e2e8/'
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


def campo(raiz, rotulo):
    """O campo de um rótulo (o Campo do kit: o rótulo e o controle no mesmo bloco)."""
    return raiz.locator(f'div:has(> span.rotulo:has-text("{rotulo}"))').locator('input, select').first


def proximo(pg):
    pg.locator('[data-assistente] [data-proximo]').click()
    pg.wait_for_timeout(700)


def passo(pg):
    return pg.locator('[data-assistente] [data-numero-do-passo]').inner_text()


def primeira_abertura(pg, base):
    """Desmarca a primeira abertura e abre o programa de novo: o assistente tem de aparecer sozinho."""
    pg.goto(base)
    pg.wait_for_timeout(1000)
    api(pg, 'primeira_abertura_marcar', {'feita': False})
    pg.reload()
    pg.locator('[data-assistente]').wait_for(timeout=15000)


def erp_assistente(pg):
    """[F7-R05] o assistente do ERP do começo ao fim."""
    primeira_abertura(pg, ERP)
    a = pg.locator('[data-assistente]')
    conferir(a.locator('[data-passos] li').all_inner_texts() == ['1\nEmpresa', '2\nCusto da hora', '3\nCatálogo', '4\nClientes', '5\nTela inicial']
             or a.locator('[data-passos] li').count() == 5, '[F7-R05] os cinco passos não estão na lista')
    conferir(passo(pg) == 'Passo 1 de 5', f'[F7-R05] começou em "{passo(pg)}"')
    pg.screenshot(path=F + 'f7-1-erp-empresa.png')
    # a empresa: a razão social é obrigatória
    proximo(pg)
    conferir(passo(pg) == 'Passo 1 de 5', '[F7-R05] seguiu sem a razão social')
    campo(a, 'Razão social').fill('Engenharia Exemplo da Fase 7 Ltda')
    proximo(pg)
    # o custo da hora: 12.000 por mês ÷ 120 horas = R$ 100,00
    conferir(passo(pg) == 'Passo 2 de 5', '[F7-R05] não foi ao custo da hora')
    campo(a, 'Quanto o mês custa').fill('12000')
    pg.wait_for_timeout(300)
    conferir('100,00' in a.locator('[data-hora]').inner_text(), '[F7-R05] a hora não deu R$ 100,00')
    proximo(pg)
    # o catálogo pelos modelos: marca os dois primeiros
    a.locator('[data-modelos] input[type=checkbox]').nth(0).check()
    a.locator('[data-modelos] input[type=checkbox]').nth(1).check()
    pg.screenshot(path=F + 'f7-2-erp-catalogo.png')
    proximo(pg)
    # os clientes: cadastra um pelo nome
    campo(a, 'Nome do cliente').fill('Cliente Exemplo da Fase 7')
    a.get_by_role('button', name='Adicionar').click()
    pg.wait_for_timeout(600)
    conferir('Cliente Exemplo da Fase 7' in a.locator('[data-clientes]').inner_text(), '[F7-R05] o cliente não entrou')
    proximo(pg)
    # a tela inicial: Projetos; "Concluir" fecha e abre a tela escolhida
    conferir(passo(pg) == 'Passo 5 de 5', '[F7-R05] não chegou à tela inicial')
    a.locator('label', has_text='Projetos').first.click()
    conferir(a.locator('[data-proximo]').inner_text() == 'Concluir', '[F7-R05] o último passo não diz Concluir')
    proximo(pg)
    pg.wait_for_timeout(800)
    conferir(pg.locator('[data-assistente]').count() == 0, '[F7-R05] o assistente não fechou')
    conferir('#/projetos' in pg.url, f'[F7-R05] não abriu a tela inicial escolhida ({pg.url})')
    # o que o assistente gravou
    conferir(api(pg, 'empresa_ver')['razao_social'] == 'Engenharia Exemplo da Fase 7 Ltda', '[F7-R05] a empresa não foi gravada')
    conferir(len(api(pg, 'custo_hora_listar')) == 1, '[F7-R05] o custo da hora não foi gravado')
    conferir(len(api(pg, 'servico_listar', {'busca': '', 'arquivados': False})) == 2, '[F7-R05] o catálogo não tem os dois modelos')
    conferir(api(pg, 'primeira_abertura_ver')['feita'], '[F7-R05] a primeira abertura não ficou marcada')
    # abrir de novo não mostra o assistente
    pg.reload()
    pg.wait_for_timeout(2500)
    conferir(pg.locator('[data-assistente]').count() == 0, '[F7-R05] o assistente voltou sem pedir')
    print('ERP: o assistente pediu a empresa, a hora, o catálogo, os clientes e a tela inicial')


def refazer_e_pular(pg, base, nome):
    """Refazer pela engrenagem (Configurações → Primeira abertura) e pular o assistente."""
    pg.goto(base + '#/config?secao=primeira')
    pg.get_by_role('button', name='Abrir o assistente').click()
    pg.locator('[data-assistente]').wait_for()
    pg.locator('[data-pular-assistente]').click()
    pg.wait_for_timeout(800)
    conferir(pg.locator('[data-assistente]').count() == 0, f'[{nome}] "Pular o assistente" não fechou')
    conferir(api(pg, 'primeira_abertura_ver')['feita'], f'[{nome}] pular não marcou a primeira abertura')


def crm_assistente(pg):
    """[F7-R06] o assistente do CRM: escritório e catálogo gravam; e-mail e IA local são opcionais."""
    primeira_abertura(pg, CRM)
    a = pg.locator('[data-assistente]')
    conferir(a.locator('[data-passos] li').count() == 4, '[F7-R06] não são quatro passos')
    conferir(a.locator('[data-passos] li', has_text='opcional').count() == 2, '[F7-R06] o e-mail e a IA não estão como opcionais')
    pg.screenshot(path=F + 'f7-3-crm-escritorio.png')
    campo(a, 'Razão social').fill('Escritório Exemplo da Fase 7 Ltda')
    campo(a, 'Registro CREA').fill('CREA-MG nº 000000/D')
    proximo(pg)
    conferir(passo(pg) == 'Passo 2 de 4', '[F7-R06] não foi ao catálogo')
    if a.locator('[data-catalogo-do-erp]').count() == 0:
        campo(a, 'Serviço').fill('PMOC da fase 7')
        a.get_by_role('button', name='Adicionar').click()
        pg.wait_for_timeout(600)
        conferir('PMOC da fase 7' in a.locator('[data-servicos]').inner_text(), '[F7-R06] o serviço não entrou')
    proximo(pg)
    # o e-mail e a IA local: opcionais
    conferir(passo(pg) == 'Passo 3 de 4', '[F7-R06] não foi ao e-mail')
    pg.screenshot(path=F + 'f7-4-crm-email.png')
    a.get_by_role('button', name='Pular este passo').click()
    pg.wait_for_timeout(500)
    conferir(passo(pg) == 'Passo 4 de 4', '[F7-R06] não foi à IA local')
    a.get_by_role('button', name='Pular este passo').click()
    pg.wait_for_timeout(900)
    conferir(pg.locator('[data-assistente]').count() == 0, '[F7-R06] o assistente não fechou no fim')
    conferir(api(pg, 'escritorio_ver')['razao_social'] == 'Escritório Exemplo da Fase 7 Ltda', '[F7-R06] o escritório não foi gravado')
    conferir(api(pg, 'primeira_abertura_ver')['feita'], '[F7-R06] a primeira abertura não ficou marcada')
    print('CRM: o assistente pediu o escritório e o catálogo; o e-mail e a IA ficaram para depois')


def erp_com_os_dados_do_crm(pg):
    """[F7-R05] com a integração ligada, a empresa do assistente vem com o que o Eng CRM tem (o CREA,
    vazio no ERP, chega do escritório do CRM)."""
    pg.goto(ERP)
    pg.wait_for_timeout(800)
    api(pg, 'integracao_salvar', {'dados': {'endereco': '127.0.0.1:8794', 'chave': 'chave-e2e8-ficticia', 'ligada': True}})
    pg.goto(ERP + '#/config?secao=primeira')
    pg.get_by_role('button', name='Abrir o assistente').click()
    a = pg.locator('[data-assistente]')
    a.locator('[data-do-crm]').wait_for(timeout=15000)
    conferir(campo(a, 'Registro no CREA').input_value() == 'CREA-MG nº 000000/D', '[F7-R05] o CREA não veio do Eng CRM')
    conferir(campo(a, 'Razão social').input_value() == 'Engenharia Exemplo da Fase 7 Ltda', '[F7-R05] o dado do ERP foi trocado pelo do CRM')
    pg.screenshot(path=F + 'f7-5-erp-dados-do-crm.png')
    a.locator('[data-pular-assistente]').click()
    print('ERP: com a integração ligada, a empresa veio com o CREA do Eng CRM')


def main():
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page(viewport={'width': 1366, 'height': 768})
        erp_assistente(pg)
        refazer_e_pular(pg, ERP, 'F7-R05')
        crm_assistente(pg)
        refazer_e_pular(pg, CRM, 'F7-R06')
        erp_com_os_dados_do_crm(pg)
        b.close()
    if erros:
        print('FALHAS:', *erros, sep='\n  ')
        sys.exit(1)
    print('fase 7: tudo conferido [F7-R05] [F7-R06]')


if __name__ == '__main__':
    main()
