# Ponta a ponta da fase 24 (docs/acabamento/fase-24.md): mais fontes públicas no Eng CRM.
#   [F24-R02] [F24-R03] [F24-R06] Configurações › Bases públicas importa o CTF do IBAMA, o Censo Escolar, os empregos
#             (RAIS e Novo Caged, pelo FTP, em 7z) e as CAT, de portais de teste;
#   [F24-R06] a tela Setores da cidade mostra os setores de Juiz de Fora com mais empregados e mais acidentes, e as
#             abas trocam a ordem;
#   [F24-R01] Configurações › Validação de contatos tem o cartão do Portal da Transparência, com a chave escondida.
# O Raio-X da empresa com as bases novas tem o teste de integração (`crates/core/tests/bases_fase24.rs`).
#
# Os portais de teste são um servidor HTTP (porta 8794) e um FTP (porta 2121) nesta mesma execução, com arquivos no
# leiaute de cada órgão (dados fictícios; o 7z sai do programa 7z). O Eng CRM sobe apontando para eles:
#   export ENG_BASE_IBAMA_CTF=http://127.0.0.1:8794/ibama ENG_BASE_INEP_ESCOLAS=http://127.0.0.1:8794/inep \
#          ENG_BASE_CAT=http://127.0.0.1:8794/inss ENG_BASE_EMPREGO=ftp://127.0.0.1:2121/pdet/microdados
#   (cd app && pnpm build) && bash tools/ponta_a_ponta/so-crm.sh && python3 tools/ponta_a_ponta/fase24.py
# Precisa do pyftpdlib (pip install pyftpdlib) e do 7z (p7zip-full).
import datetime, http.server, io, json, logging, os, subprocess, sys, tempfile, threading, zipfile
from playwright.sync_api import sync_playwright

CRM = 'http://127.0.0.1:8788/'
F = '/tmp/claude-0/e2e8/'
PORTA, PORTA_FTP = 8794, 2121
INDUSTRIA, COLEGIO = '11222333000181', '44555666000150'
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


def zip_de(nome, conteudo):
    """Um zip com um arquivo."""
    b = io.BytesIO()
    with zipfile.ZipFile(b, 'w', zipfile.ZIP_DEFLATED) as z:
        z.writestr(nome, conteudo)
    return b.getvalue()


def ckan(recursos):
    """A resposta do package_show de um portal CKAN."""
    base = f'http://127.0.0.1:{PORTA}'
    r = [{'name': n, 'format': f, 'url': base + c, 'last_modified': '2026-11-30T10:00:00'} for n, c, f in recursos]
    return json.dumps({'success': True, 'result': {'resources': r}}).encode()


def cat_zip(dia):
    """Um mês das CAT em Juiz de Fora: construção (6, uma com morte), restaurante (2) e frigorífico (4)."""
    linhas = ['Data Acidente;CNAE2.0 Empregador;CNAE2.0 Empregador;Indica Óbito Acidente;Munic Empr;Tipo do Acidente;CNPJ/CEI Empregador']
    for cnae, nome, obito, n in [('4120', 'Construcao de Edific', 'Não', 5), ('4120', 'Construcao de Edific', 'Sim', 1),
                                 ('5611', 'Restaurantes', 'Não', 2), ('1011', 'Abate de Reses', 'Não', 4)]:
        linhas += [f'{dia}/09/2026;{cnae};{nome};{obito};313670-Juiz de Fora;Típico;{INDUSTRIA}'] * n
    return zip_de('D.SDA.PDA.005.CAT.csv', ('\n'.join(linhas) + '\n').encode('latin-1'))


def censo_zip():
    """O Censo Escolar: o colégio privado e uma escola estadual (que fica de fora)."""
    t = ('SG_UF;NO_MUNICIPIO;NO_ENTIDADE;CO_ENTIDADE;TP_DEPENDENCIA;TP_SITUACAO_FUNCIONAMENTO;NU_CNPJ_ESCOLA_PRIVADA;'
         'NU_CNPJ_MANTENEDORA;QT_MAT_BAS;QT_SALAS_UTILIZA_CLIMATIZADAS;IN_ACESSIBILIDADE_ELEVADOR\n'
         f'MG;Juiz de Fora;COLÉGIO EXEMPLO;31000001;4;1;{COLEGIO};;820;24;1\n'
         'MG;Juiz de Fora;ESCOLA ESTADUAL EXEMPLO;31000002;2;1;;;300;0;0\n')
    return zip_de('microdados/dados/microdados_ed_basica.csv', t.encode('latin-1'))


TABELA = {
    '/ibama/api/3/action/package_show?id=pessoas-juridicas-inscritas-no-ctf-app':
        ckan([('Pessoas Jurídicas - MG', '/ibama/MG/pessoasJuridicas.csv', 'CSV'),
              ('Pessoas Jurídicas - SP', '/ibama/SP/pessoasJuridicas.csv', 'CSV')]),
    '/ibama/MG/pessoasJuridicas.csv': ('CNPJ;Razão Social;Categoria;Atividade;Situação Cadastral;Município;UF\n'
                                       f'{INDUSTRIA};INDUSTRIA EXEMPLO LTDA;Indústria Química;Fabricação de resinas;Ativa;'
                                       'Juiz de Fora;MG\n').encode('latin-1'),
    '/inss/api/3/action/package_show?id=comunicacoes-de-acidente-de-trabalho-cat-plano-de-dados-abertos-jun-2023-a-dez-2027':
        ckan([('CAT - Setembro 2026', '/inss/D.SDA.PDA.005.CAT.202609.ZIP', 'ZIP')]),
    '/inss/D.SDA.PDA.005.CAT.202609.ZIP': cat_zip('10'),
}


class Portais(http.server.BaseHTTPRequestHandler):
    """Os portais de teste: o arquivo do endereço ou 404; o censo para qualquer ano."""

    def corpo(self):
        if self.path.startswith('/inep/microdados_censo_escolar_'):
            return censo_zip()
        return TABELA.get(self.path)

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


def sete_z(pasta, nome, texto, codificacao):
    """Um 7z com o texto dentro, pelo programa 7z (como o Ministério do Trabalho publica)."""
    with tempfile.TemporaryDirectory() as d:
        with open(os.path.join(d, nome), 'wb') as a:
            a.write(texto.encode(codificacao))
        destino = os.path.join(pasta, nome.rsplit('.', 1)[0] + '.7z')
        subprocess.run(['7z', 'a', '-bd', '-y', destino, os.path.join(d, nome)], check=True, stdout=subprocess.DEVNULL)


def ftp_de_teste():
    """O FTP do Ministério do Trabalho de mentira: a RAIS do ano passado e o Caged do mês passado."""
    from pyftpdlib.authorizers import DummyAuthorizer
    from pyftpdlib.handlers import FTPHandler
    from pyftpdlib.servers import FTPServer
    logging.getLogger('pyftpdlib').setLevel(logging.WARNING)
    raiz = tempfile.mkdtemp(prefix='eng-ftp-')
    hoje = datetime.date.today()
    rais = os.path.join(raiz, 'pdet/microdados/RAIS', str(hoje.year - 1))
    os.makedirs(rais)
    sete_z(rais, 'RAIS_ESTAB_PUB.txt', 'CNAE 2.0 Classe;Qtd Vínculos Ativos;Município;UF\n'
           '41204;1200;313670;31\n41204;800;313670;31\n56112;3000;313670;31\n10112;400;313670;31\n41204;900;355030;35\n',
           'latin-1')
    mes = hoje.replace(day=1) - datetime.timedelta(days=1)
    am = f'{mes.year}{mes.month:02d}'
    caged = os.path.join(raiz, 'pdet/microdados/NOVO CAGED', str(mes.year), am)
    os.makedirs(caged)
    sete_z(caged, f'CAGEDMOV{am}.txt', 'competênciamov;uf;município;subclasse;saldomovimentação\n'
           + f'{am};31;313670;4120400;1\n' * 30 + f'{am};31;313670;5611201;-1\n' * 12, 'utf-8')
    a = DummyAuthorizer()
    a.add_anonymous(raiz)
    h = FTPHandler
    h.authorizer = a
    h.passive_ports = range(30000, 30100)
    s = FTPServer(('127.0.0.1', PORTA_FTP), h)
    threading.Thread(target=s.serve_forever, daemon=True).start()


def receita_de_teste():
    """A base da Receita de MG (as bases guardam só as UFs da Receita)."""
    sql = ("SET search_path = crm, public; INSERT INTO receita_importacao (uf, mes, estabelecimentos) "
           "VALUES ('MG', '2026-10', 1) ON CONFLICT DO NOTHING;")
    subprocess.run(['psql', '-h', '127.0.0.1', '-U', 'postgres', '-d', 'eng_crm_e2e8', '-qc', sql], check=True,
                   env={**os.environ, 'PGPASSWORD': 'eng'})


def bases(pg):
    """[F24-R02] [F24-R03] [F24-R06] as quatro bases novas importam pela tela."""
    pg.goto(CRM + '#/config?secao=bases')
    sec = pg.locator('#bases')
    sec.wait_for()
    for nome in ['Atividades poluidoras (CTF do IBAMA)', 'Escolas privadas (Censo Escolar)',
                 'Empregos por setor (RAIS e Novo Caged)', 'Acidentes de trabalho (CAT do INSS)']:
        sec.locator('label', has_text=nome).locator('input[type=checkbox]').check()
    sec.get_by_role('button', name='Importar ou atualizar').click()
    for _ in range(240):
        pg.wait_for_timeout(500)
        s = api(pg, 'bases_status')
        if not s['tarefa']['ativo']:
            break
    conferir(not s['tarefa']['erro'], f"a importação deu erro: {s['tarefa']['erro']}")
    regs = {b['fonte']: b['registros'] for b in s['bases']}
    conferir((regs.get('ibama_ctf'), regs.get('inep_escolas'), regs.get('emprego'), regs.get('cat')) == (1, 1, 3, 12),
             f'[F24-R02] [F24-R03] [F24-R06] os registros não batem: {regs}')
    pg.wait_for_timeout(1200)
    pg.screenshot(path=F + 'f24-1-bases-publicas.png', full_page=True)
    print('   registros:', {k: regs.get(k) for k in ('ibama_ctf', 'inep_escolas', 'emprego', 'cat')})


def primeiras(tabela, n=3):
    """Os CNAE das primeiras linhas da tabela."""
    return [tabela.locator('tbody tr').nth(i).get_attribute('data-cnae') for i in range(n)]


def setores(pg, largura):
    """[F24-R06] a tela Setores da cidade."""
    pg.set_viewport_size({'width': largura, 'height': 900})
    pg.goto(CRM + '#/setores-cidade')
    tabela = pg.locator('[data-setores]')
    tabela.wait_for(timeout=15000)
    pg.wait_for_timeout(600)
    cidade = pg.locator('[data-cidade]')
    conferir('Juiz de Fora/MG' in cidade.locator('option:checked').inner_text(), '[F24-R06] a cidade não é Juiz de Fora')
    ordem = primeiras(tabela)
    conferir(ordem == ['5611', '4120', '1011'], f'[F24-R06] a ordem por empregados: {ordem}')
    conferir(pg.locator('[data-total-vinculos]').inner_text().strip() == '5.400', '[F24-R06] o total de empregados')
    pg.locator('[role=tab]').nth(1).click()  # Mais acidentes
    pg.wait_for_timeout(400)
    ordem = primeiras(tabela)
    conferir(ordem == ['4120', '1011', '5611'], f'[F24-R06] a ordem por acidentes: {ordem}')
    conferir('com morte' in tabela.locator('tbody tr').first.inner_text(), '[F24-R06] a morte na construção')
    pg.screenshot(path=F + f'f24-2-setores-{largura}.png', full_page=True)
    pg.locator('[role=tab]').nth(0).click()


def transparencia(pg):
    """[F24-R01] o cartão do Portal da Transparência, com a chave escondida."""
    pg.goto(CRM + '#/config?secao=validacao')
    campo = pg.locator('[data-chave-transparencia]')
    campo.wait_for(timeout=15000)
    conferir(campo.get_attribute('type') == 'password', '[F24-R01] a chave aparece na tela')
    campo.scroll_into_view_if_needed()
    pg.screenshot(path=F + 'f24-3-transparencia.png')


def main():
    srv = http.server.ThreadingHTTPServer(('127.0.0.1', PORTA), Portais)
    threading.Thread(target=srv.serve_forever, daemon=True).start()
    ftp_de_teste()
    receita_de_teste()
    with sync_playwright() as p:
        b = p.chromium.launch()
        pg = b.new_page(viewport={'width': 1366, 'height': 900})
        msgs = []
        pg.on('pageerror', lambda e: msgs.append(str(e)))
        pg.goto(CRM + '#/')
        pg.wait_for_timeout(1500)
        print('bases públicas'); bases(pg)
        print('setores da cidade'); setores(pg, 1366); setores(pg, 1920)
        print('Portal da Transparência'); transparencia(pg)
        conferir(not msgs, f'erros de página: {msgs}')
        b.close()
    srv.shutdown()
    if erros:
        print('FALHOU:', len(erros)); sys.exit(1)
    print('fase 24: tudo certo')


if __name__ == '__main__':
    main()
