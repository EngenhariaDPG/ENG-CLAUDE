# Ponta a ponta da fase 10 do acabamento (docs/acabamento/fase-10.md): mais bases públicas.
#   [F10-R01] Eng CRM: Configurações → Bases públicas importa o CEIS e o CNEP (de um portal de teste) e a ficha da
#             empresa punida mostra o aviso em vermelho.
#   [F10-R02] [F10-R03] [F10-R04] as outras bases novas importam pela mesma tela (RNTRC, Cadastur, CNES).
#   [F10-R05] a campanha nova tem o filtro "Está na base".
#   [F10-R07] Eng ERP: Catálogo → "Importar o SINAPI" com a planilha de exemplo; no serviço, "Buscar no SINAPI" põe a
#             linha com o código, o preço e o mês de referência na composição.
#
# Os portais de teste são um servidor nesta mesma execução (porta 8793), com arquivos no leiaute de cada órgão (dados
# fictícios). O Eng CRM sobe apontando para ele:
#   export ENG_BASE_SANCOES=http://127.0.0.1:8793/download-de-dados ENG_BASE_RNTRC=http://127.0.0.1:8793 \
#          ENG_BASE_CADASTUR=http://127.0.0.1:8793 ENG_BASE_CNES=http://127.0.0.1:8793/cnes/
#   bash tools/ponta_a_ponta/so-erp.sh && bash tools/ponta_a_ponta/so-crm.sh && python3 tools/ponta_a_ponta/fase10.py
import datetime, http.server, io, json, os, subprocess, sys, threading, zipfile
import openpyxl
from playwright.sync_api import sync_playwright

CRM = 'http://127.0.0.1:8788/'
ERP = 'http://127.0.0.1:8799/'
F = '/tmp/claude-0/e2e8/'
PORTA = 8793
CONSTRUTORA, TRANSPORTADORA, HOTEL, HOSPITAL = '11222333000181', '22333444000105', '33444555000110', '44555666000150'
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


# ------------------------------------------------------------------ os arquivos dos portais (dados fictícios)
def zip_de(nome, conteudo):
    b = io.BytesIO()
    with zipfile.ZipFile(b, 'w') as z:
        z.writestr(nome, conteudo)
    return b.getvalue()


def sancoes(cadastro, linhas):
    t = ('"CADASTRO";"TIPO DE PESSOA";"CPF OU CNPJ DO SANCIONADO";"RAZÃO SOCIAL - CADASTRO RECEITA";"CATEGORIA DA SANÇÃO";'
         '"DATA INÍCIO SANÇÃO";"DATA FINAL SANÇÃO";"ÓRGÃO SANCIONADOR";"UF ÓRGÃO SANCIONADOR"\r\n')
    for cnpj, cat, ini, fim in linhas:
        t += f'"{cadastro}";"J";"{cnpj}";"EMPRESA EXEMPLO";"{cat}";"{ini}";"{fim}";"Prefeitura Exemplo";"MG"\r\n'
    return zip_de(f'{cadastro.lower()}.csv', t.encode('latin-1'))


def xlsx(abas):
    """Uma planilha com as abas {nome: [linhas]}."""
    wb = openpyxl.Workbook()
    wb.remove(wb.active)
    for nome, linhas in abas.items():
        a = wb.create_sheet(nome)
        for l in linhas:
            a.append(l)
    b = io.BytesIO()
    wb.save(b)
    return b.getvalue()


CNES = {
    'tbEquipamento202610.csv': '"CO_EQUIPAMENTO";"DS_EQUIPAMENTO";"TP_EQUIPAMENTO"\n"51";"CONTROLE AMBIENTAL/AR-CONDICIONADO CENTRAL";"5"\n"53";"USINA DE OXIGENIO";"5"\n',
    'tbEstabelecimento202610.csv': f'"CO_UNIDADE";"CO_CNES";"NU_CNPJ_MANTENEDORA";"NO_RAZAO_SOCIAL";"NO_FANTASIA";"NU_CNPJ";"CO_ESTADO_GESTOR"\n"3136702000001";"2000001";"";"HOSPITAL EXEMPLO LTDA";"HOSPITAL EXEMPLO";"{HOSPITAL}";"31"\n',
    'rlEstabEquipamento202610.csv': '"CO_UNIDADE";"CO_EQUIPAMENTO";"TP_EQUIPAMENTO";"QT_EXISTENTE";"QT_USO"\n"3136702000001";"51";"5";"2";"2"\n"3136702000001";"53";"5";"1";"1"\n',
}


def cnes_zip():
    b = io.BytesIO()
    with zipfile.ZipFile(b, 'w') as z:
        for n, t in CNES.items():
            z.writestr(n, t)
    return b.getvalue()


def arquivos():
    hoje = datetime.date.today().strftime('%Y%m%d')
    base = f'http://127.0.0.1:{PORTA}'
    ckan = lambda url, fmt: json.dumps({'result': {'resources': [
        {'url': base + url, 'name': 'Out26', 'format': fmt, 'last_modified': '2026-11-01T00:00:00'}]}}).encode()
    cad = xlsx({'Cadastur': [['Cadastur - Meios de Hospedagem'], [], ['CNPJ', 'Nome Fantasia', 'Tipo de Atividade', 'Município', 'UF'],
                             [HOTEL, 'Hotel Exemplo', 'Hotel', 'Juiz de Fora', 'MG']]})
    return {
        f'/download-de-dados/ceis/{hoje}': sancoes('CEIS', [(CONSTRUTORA, 'Impedimento de licitar e contratar', '01/02/2026', '01/02/2028')]),
        f'/download-de-dados/cnep/{hoje}': sancoes('CNEP', [('55666777000199', 'Multa', '01/03/2026', '')]),
        '/api/3/action/package_show?id=rntrc': ckan('/rntrc.csv', 'CSV'),
        '/api/3/action/package_show?id=meios-de-hospedagem': ckan('/cadastur.xlsx', 'XLSX'),
        '/rntrc.csv': ('nome_transportador;cpfcnpjtransportador;numero_rntrc;situacao_rntrc;municipio;uf;categoria_transportadora\n'
                       f'TRANSPORTES EXEMPLO LTDA;{TRANSPORTADORA};012345678;ATIVO;JUIZ DE FORA;MG;ETC\n').encode(),
        '/cadastur.xlsx': cad,
    }


class Portais(http.server.BaseHTTPRequestHandler):
    """Os portais de teste: o arquivo do endereço ou 404; a base do CNES para qualquer mês."""
    tabela = {}

    def corpo(self):
        if self.path.startswith('/cnes/BASE_DE_DADOS_CNES_'):
            return cnes_zip()
        return self.tabela.get(self.path)

    def responder(self, com_corpo):
        c = self.corpo()
        self.send_response(200 if c is not None else 404)
        self.send_header('Content-Length', str(len(c or b'')))
        self.end_headers()
        if com_corpo and c:
            self.wfile.write(c)

    def do_GET(self):
        self.responder(True)

    def do_HEAD(self):
        self.responder(False)

    def log_message(self, *a):
        pass


def receita_de_teste():
    """As quatro empresas na base da Receita de MG (o CNES guarda só as UFs da Receita)."""
    sql = ["SET search_path = crm, public;",
           "INSERT INTO receita_importacao (uf, mes, estabelecimentos) VALUES ('MG', '2026-10', 4) ON CONFLICT DO NOTHING;"]
    for i, c in enumerate([CONSTRUTORA, TRANSPORTADORA, HOTEL, HOSPITAL]):
        sql.append(f"INSERT INTO receita_empresa (cnpj_basico, razao_social) VALUES ({int(c[:8])}, 'EMPRESA EXEMPLO {i}') ON CONFLICT DO NOTHING;")
        sql.append(f"INSERT INTO receita_estabelecimento (cnpj, cnpj_basico, cnae_principal, uf, municipio) VALUES ('{c}', {int(c[:8])}, 4120400, 'MG', 4733);")
    subprocess.run(['psql', '-h', '127.0.0.1', '-U', 'postgres', '-d', 'eng_crm_e2e8', '-qc', ' '.join(sql)], check=True,
                   env={**os.environ, 'PGPASSWORD': 'eng'})


# ------------------------------------------------------------------ Eng CRM
def crm_bases(pg):
    """[F10-R01] a [F10-R04]: as quatro bases novas importam pela tela."""
    pg.goto(CRM + '#/config?secao=bases')
    sec = pg.locator('#bases')
    sec.wait_for()
    for nome in ['Empresas punidas (CEIS e CNEP)', 'Transportadoras de carga (RNTRC)', 'Hotéis e pousadas (Cadastur)', 'Equipamentos de saúde (CNES)']:
        sec.locator('label', has_text=nome).locator('input[type=checkbox]').check()
    sec.get_by_role('button', name='Importar ou atualizar').click()
    for _ in range(120):
        pg.wait_for_timeout(500)
        s = api(pg, 'bases_status')
        if not s['tarefa']['ativo']:
            break
    conferir(not s['tarefa']['erro'], f"[F10-R01] a importação deu erro: {s['tarefa']['erro']}")
    regs = {b['fonte']: b['registros'] for b in s['bases']}
    conferir((regs.get('sancoes'), regs.get('rntrc'), regs.get('cadastur'), regs.get('cnes_equip')) == (2, 1, 1, 2),
             f'[F10-R02] [F10-R03] [F10-R04] os registros não batem: {regs}')
    pg.wait_for_timeout(1500)
    pg.screenshot(path=F + 'f10-1-bases-publicas.png', full_page=True)
    print('Eng CRM: as quatro bases novas importadas')


def crm_ficha(pg):
    """[F10-R01] a ficha da empresa punida mostra o aviso vermelho."""
    e = api(pg, 'empresa_criar', {'dados': {'razao_social': 'Construtora Exemplo Ltda', 'cnpj': CONSTRUTORA, 'cidade': 'Juiz de Fora',
                                            'uf': 'MG', 'cliente': True, 'fornecedor': False}})
    pg.goto(CRM + f"#/empresas/{e['id']}")
    aviso = pg.locator('[data-sancoes]')
    aviso.wait_for(timeout=10000)
    conferir('Impedimento de licitar e contratar' in aviso.inner_text(), f'[F10-R01] o aviso não mostra a sanção: {aviso.inner_text()!r}')
    pg.screenshot(path=F + 'f10-2-empresa-punida.png')
    print('Eng CRM: a ficha da empresa punida')


def crm_campanha(pg):
    """[F10-R05] o filtro "Está na base" na campanha nova."""
    pg.goto(CRM + '#/campanhas/nova')
    f = pg.locator('[data-filtro-bases]')
    f.wait_for(timeout=10000)
    for t in ['Com obra ativa no CNO', 'Transportadoras de carga (RNTRC)', 'Hotéis e pousadas (Cadastur)']:
        conferir(f.get_by_text(t).count() == 1, f'[F10-R05] o filtro não tem "{t}"')
    conferir(pg.get_by_text('Manter as empresas punidas (CEIS e CNEP)').count() == 1, '[F10-R05] falta a opção das punidas')
    print('Eng CRM: o filtro "Está na base" da campanha')


# ------------------------------------------------------------------ Eng ERP
def erp_sinapi(pg):
    """[F10-R07] importar a planilha e buscar no serviço."""
    plan = F + 'SINAPI_Referencia_2026_10.xlsx'
    linhas = [['SINAPI - Mês de referência: 10/2026'], [], ['Código do Insumo', 'Descrição do Insumo', 'Unidade', 'MG', 'SP'],
              [88316, 'SERVENTE DE OBRAS', 'H', 23.5, 30], [370, 'AREIA MEDIA - POSTO JAZIDA/FORNECEDOR', 'M3', 110, 120]]
    with open(plan, 'wb') as a:
        a.write(xlsx({'ISD': linhas, 'ICD': linhas}))
    pg.goto(ERP + '#/catalogo')
    pg.get_by_role('button', name='Importar o SINAPI').click()
    m = pg.locator('[data-importar-sinapi]')
    m.wait_for()
    m.locator('input[type=file]').set_input_files(plan)
    m.get_by_text('Importado: 10/2026').wait_for(timeout=15000)
    pg.screenshot(path=F + 'f10-3-importar-sinapi.png')
    pg.keyboard.press('Escape')
    pg.goto(ERP + '#/catalogo/novo')
    pg.get_by_role('button', name='Buscar no SINAPI').click()
    b = pg.locator('[data-buscar-sinapi]')
    b.locator('input').first.fill('servente')
    b.get_by_role('button', name='Buscar').click()
    linha = b.locator('tr[data-sinapi="88316"]')
    linha.wait_for(timeout=10000)
    conferir('23,50' in linha.inner_text(), f'[F10-R07] o preço de MG não aparece: {linha.inner_text()!r}')
    pg.screenshot(path=F + 'f10-4-buscar-sinapi.png')
    linha.get_by_role('button', name='Usar').click()
    pg.wait_for_timeout(500)
    descricoes = [d.input_value() for d in pg.locator('input[aria-label="Descrição"]').all()]
    conferir(any(d.startswith('SINAPI 88316 — SERVENTE DE OBRAS') and '(ref. 10/2026, MG)' in d for d in descricoes),
             f'[F10-R07] a linha da composição não veio do SINAPI: {descricoes}')
    pg.screenshot(path=F + 'f10-5-servico-com-sinapi.png', full_page=True)
    print('Eng ERP: o SINAPI importado e na composição do serviço')


def main():
    Portais.tabela = arquivos()
    srv = http.server.ThreadingHTTPServer(('127.0.0.1', PORTA), Portais)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    receita_de_teste()
    try:
        with sync_playwright() as p:
            b = p.chromium.launch()
            crm = b.new_page(viewport={'width': 1366, 'height': 768})
            crm.goto(CRM)
            crm.wait_for_timeout(1500)
            crm_bases(crm)
            crm_ficha(crm)
            crm_campanha(crm)
            erp = b.new_page(viewport={'width': 1366, 'height': 768})
            erp.goto(ERP)
            erp.wait_for_timeout(1500)
            erp_sinapi(erp)
            b.close()
    finally:
        srv.shutdown()
    if erros:
        print('FALHAS:', *erros, sep='\n  ')
        sys.exit(1)
    print('fase 10: tudo conferido [F10-R01] [F10-R02] [F10-R03] [F10-R04] [F10-R05] [F10-R07]')


if __name__ == '__main__':
    main()
