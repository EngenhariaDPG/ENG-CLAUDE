# Os três instaladores da fase 7 do acabamento (docs/acabamento/fase-7.md).
#
# Sem argumento, confere os arquivos (rápido, sem Wine):
#   [F7-R01] as imagens: os tamanhos que o NSIS pede (164 × 314 e 150 × 57), o mesmo desenho nos três
#            (o mesmo fundo grafite) e a faixa na cor de cada programa;
#   [F7-R02] os nomes: nenhum texto que aparece na tela usa um nome antigo (Eng Comercial, "o Eng" sozinho,
#            Eng Servidor); o nome de cada um é Eng CRM, Eng ERP ou Eng ERP Financeiro;
#   [F7-R03] a boas-vindas tem no máximo três linhas e toda etapa usa o macro "Nome, n de N";
#   [F7-R04] o fim tem "Abrir o …" marcado e a desinstalação começa dizendo onde os dados ficam.
#
# Com --wine, instala os três pela tela no Wine (Xvfb, cliques de verdade) e tira a foto de cada página
# (boas-vindas, pasta, etapas, fim e a primeira página da desinstalação) [F7-R03] [F7-R04]:
#   python3 tools/ponta_a_ponta/instaladores.py --wine CRM.exe ERP.exe FIN.exe
# As fotos ficam em /tmp/claude-0/f7/fotos/ (para conferir de olho e mandar ao Denys).
import os, re, subprocess, sys, time
from pathlib import Path
from PIL import Image

RAIZ = Path(__file__).resolve().parents[2]
NSI = {
    'crm': RAIZ / 'installer' / 'eng.nsi',
    'erp': RAIZ / 'erp' / 'instalador' / 'erp.nsi',
    'financeiro': RAIZ / 'erp' / 'instalador' / 'financeiro.nsi',
}
IMAGENS = {
    'crm': (RAIZ / 'installer' / 'imagens', (0x2f, 0xa4, 0xd9)),
    'erp': (RAIZ / 'erp' / 'instalador' / 'imagens', (0x8b, 0x98, 0xff)),
    'financeiro': (RAIZ / 'erp' / 'instalador' / 'imagens-financeiro', (0x3f, 0xb6, 0x8b)),
}
NOME = {'crm': 'Eng CRM', 'erp': 'Eng ERP', 'financeiro': 'Eng ERP Financeiro'}
erros = []


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def perto(a, b, folga=6):
    """Duas cores quase iguais (a conversão para BMP pode mudar uma unidade)."""
    return all(abs(x - y) <= folga for x, y in zip(a, b))


def imagens():
    """[F7-R01] tamanho, o mesmo fundo nos três e a faixa na cor do programa."""
    fundos = set()
    for prog, (pasta, cor) in IMAGENS.items():
        bv = Image.open(pasta / 'boas-vindas.bmp').convert('RGB')
        cab = Image.open(pasta / 'cabecalho.bmp').convert('RGB')
        conferir(bv.size == (164, 314), f'[F7-R01] {prog}: boas-vindas {bv.size}, o NSIS pede 164 × 314')
        conferir(cab.size == (150, 57), f'[F7-R01] {prog}: cabeçalho {cab.size}, o NSIS pede 150 × 57')
        conferir(perto(bv.getpixel((80, 310)), cor), f'[F7-R01] {prog}: a faixa da boas-vindas não está na cor do programa')
        conferir(perto(cab.getpixel((75, 55)), cor), f'[F7-R01] {prog}: a faixa do cabeçalho não está na cor do programa')
        fundos.add(bv.getpixel((3, 3)))
        # a marca no meio tem a cor do programa ou as do cubo (não é só o fundo)
        meio = {bv.getpixel((x, y)) for x in range(40, 125, 4) for y in range(70, 170, 4)}
        conferir(len(meio) > 4, f'[F7-R01] {prog}: a marca não aparece na boas-vindas')
    conferir(len({tuple(f) for f in fundos}) == 1, f'[F7-R01] o fundo não é o mesmo nos três: {fundos}')
    print('imagens: tamanhos, fundo comum e a cor de cada programa conferidos')


def textos_da_tela(s):
    """Os textos que o instalador mostra: as definições MUI_*TEXT/TITLE, mensagens, detalhes, a página de
    boas-vindas trocada na atualização, atalhos e o nome na lista de programas. Sem comentários e sem os
    nomes de arquivo dos programas antigos que o instalador apaga."""
    padrao = re.compile(r'^\s*(?:!define MUI_\w*(?:TEXT|TITLE)\w*|Name|BrandingText|MessageBox|DetailPrint|Abort|'
                        r'!insertmacro (?:Etapa|Detalhe)|SendMessage .*STR:|WriteRegStr HKCU "\$\{CHAVE\}" "DisplayName")')
    # (o comentário no fim da linha, depois de " ; " fora das aspas, não é texto da tela)
    return [re.sub(r'\s;\s[^"]*$', '', l) for l in s.split('\n') if padrao.match(l)]


def nomes():
    """[F7-R02] nenhum nome antigo nos textos da tela."""
    antigos = [
        (re.compile(r'Eng Comercial|\bComercial\b'), 'Eng Comercial'),
        (re.compile(r'Eng Servidor'), 'Eng Servidor'),
        # "Eng" sozinho (o nome antigo do Eng CRM): não seguido de CRM ou ERP, e fora de caminho de pasta
        (re.compile(r'(?<![\\\w])Eng(?! CRM| ERP)(?![\w\\])'), '"Eng" sem CRM ou ERP'),
    ]
    for prog, p in NSI.items():
        s = p.read_text(encoding='utf-8')
        for l in textos_da_tela(s):
            for rx, nome in antigos:
                if rx.search(l):
                    conferir(False, f'[F7-R02] {p.name}: nome antigo ({nome}): {l.strip()[:90]}')
        for l in textos_da_tela(s):
            conferir('→' not in l, f'[F7-R02] {p.name}: "→" vira um quadrado na janela do instalador: {l.strip()[:60]}')
        conferir(f'Name "{NOME[prog]} ${{VERSAO}}"' in s, f'[F7-R02] {p.name}: o Name não é "{NOME[prog]}"')
        conferir(f'"DisplayName" "{NOME[prog]}"' in s, f'[F7-R02] {p.name}: a lista de programas não mostra "{NOME[prog]}"')
    print('nomes: só Eng CRM, Eng ERP e Eng ERP Financeiro nos textos da tela')


def linhas(texto):
    return texto.split('$\\r$\\n')


def textos_curtos_e_etapas():
    """[F7-R03] boas-vindas em três linhas (no máximo 50 letras cada); etapas "Nome, n de N" de 1 a N."""
    for prog, p in NSI.items():
        s = p.read_text(encoding='utf-8')
        bv = re.search(r'!define MUI_WELCOMEPAGE_TEXT "([^"]*)"', s).group(1)  # a primeira é a da instalação
        ls = linhas(bv)
        conferir(len(ls) <= 3, f'[F7-R03] {p.name}: a boas-vindas tem {len(ls)} linhas')
        conferir(all(len(x) <= 50 for x in ls), f'[F7-R03] {p.name}: linha da boas-vindas longa demais (quebra na tela)')
        for m in re.finditer(r'STR:([^"]*)"', s):  # a boas-vindas da atualização, da reinstalação e da volta
            conferir(len(linhas(m.group(1))) <= 3, f'[F7-R03] {p.name}: boas-vindas trocada com mais de três linhas')
        total = int(re.search(r'!define ETAPAS (\d+)', s).group(1))
        numeros = [int(n) for n in re.findall(r'!insertmacro Etapa (\d+) "', s)]
        conferir(numeros == list(range(1, total + 1)), f'[F7-R03] {p.name}: as etapas {numeros} não vão de 1 a {total}')
        conferir('DetailPrint "${TEXTO}, ${NUMERO} de ${ETAPAS}"' in s, f'[F7-R03] {p.name}: a etapa não mostra "nome, n de N"')
    print('textos: boas-vindas em até três linhas; etapas numeradas nos três')


def fim_e_desinstalacao():
    """[F7-R04] "Abrir o …" marcado no fim; a desinstalação diz onde os dados ficam."""
    # a pasta dos dados de cada um, no fim de uma linha da página de desinstalação
    pastas = {'crm': r'%LOCALAPPDATA%\\Eng\$', 'erp': r'%LOCALAPPDATA%\\Eng ERP\$', 'financeiro': r'%LOCALAPPDATA%\\Eng ERP\$'}
    for prog, p in NSI.items():
        s = p.read_text(encoding='utf-8')
        conferir('!define MUI_FINISHPAGE_RUN "' in s, f'[F7-R04] {p.name}: o fim não abre o programa')
        conferir(re.search(r'MUI_FINISHPAGE_RUN_TEXT "Abrir o Eng (CRM|ERP)"', s) is not None, f'[F7-R04] {p.name}: o fim não diz "Abrir o …"')
        conferir('!define MUI_FINISHPAGE_RUN_NOTCHECKED' not in s, f'[F7-R04] {p.name}: "Abrir o programa" não vem marcado')
        des = s[s.index('!insertmacro MUI_PAGE_FINISH'):s.index('!insertmacro MUI_UNPAGE_CONFIRM')]
        conferir('!insertmacro MUI_UNPAGE_WELCOME' in des, f'[F7-R04] {p.name}: a desinstalação não tem a página que fala dos dados')
        conferir(re.search(pastas[prog], des) is not None, f'[F7-R04] {p.name}: a desinstalação não diz onde os dados ficam')
    print('fim e desinstalação: "Abrir o …" marcado; a pasta dos dados na desinstalação')


# ------------------------------------------------------------------ no Wine, pela tela

FOTOS = Path('/tmp/claude-0/f7/fotos')
TELA = ':77'
ENV = dict(os.environ, WINEPREFIX='/tmp/claude-0/wine-eng3', WINEDEBUG='-all', DISPLAY=TELA)
PROGRAMAS = Path(ENV['WINEPREFIX']) / 'drive_c/users/root/AppData/Local/Programs'


def x(*cmd):
    return subprocess.run(cmd, env=ENV, capture_output=True, text=True).stdout.strip()


def foto(nome):
    """A foto da janela do instalador (a tela tem só ela, no meio)."""
    FOTOS.mkdir(parents=True, exist_ok=True)
    caminho = FOTOS / f'{nome}.png'
    subprocess.run(['import', '-window', 'root', '/tmp/claude-0/f7/tela.png'], env=ENV)
    Image.open('/tmp/claude-0/f7/tela.png').crop((263, 216, 760, 577)).save(caminho)
    return Image.open(caminho)


def clicar_no_botao_da_direita():
    """Clica em Próximo, Instalar ou Concluir (o botão da direita, antes de Cancelar)."""
    x('xdotool', 'mousemove', '624', '554', 'click', '1')


def janelas():
    return [w for w in x('xdotool', 'search', '--onlyvisible', '--name', '.').split() if w]


def responder(caixa):
    """Fecha a caixa de pergunta ou de aviso com um clique: primeiro no botão da direita ("Não" numa
    pergunta), depois no do meio ("OK" num aviso). Sem gerenciador de janelas, a tecla não chega ao Wine."""
    g = x('xdotool', 'getwindowgeometry', caixa)
    px, py = map(int, re.search(r'Position: (\d+),(\d+)', g).groups())
    w, h = map(int, re.search(r'Geometry: (\d+)x(\d+)', g).groups())
    x('xdotool', 'mousemove', str(px + w * 61 // 100), str(py + h - 22), 'click', '1')
    time.sleep(1.5)
    if caixa in janelas():
        x('xdotool', 'mousemove', str(px + w // 2), str(py + h - 22), 'click', '1')
        time.sleep(1.5)


def pagina_com_imagem(img):
    """As páginas de boas-vindas e de fim têm a imagem escura à esquerda."""
    return sum(img.getpixel((20, 150))[:3]) < 150


def instalar_pela_tela(prog, exe, tem_pasta):
    """Instala pela tela, com a foto de cada página. Responde "Não" às perguntas do Windows que o Wine não
    tem (Visual C++) e "OK" aos avisos. Devolve se chegou ao fim com "Abrir o …" marcado."""
    subprocess.Popen(['wine', exe], env=ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(10)
    foto(f'{prog}-1-boas-vindas')
    clicar_no_botao_da_direita()
    time.sleep(3)
    if tem_pasta:
        foto(f'{prog}-2-pasta')
        clicar_no_botao_da_direita()
    n = 0
    for _ in range(240):  # até 8 minutos (o download do banco usa o que já foi baixado)
        time.sleep(2)
        if len(janelas()) > 1:  # uma pergunta ou um aviso por cima
            foto(f'{prog}-pergunta-{n}')
            responder(janelas()[-1])
            continue
        img = foto(f'{prog}-3-etapa-{n:02d}')
        n += 1
        if pagina_com_imagem(img):
            os.replace(FOTOS / f'{prog}-3-etapa-{n - 1:02d}.png', FOTOS / f'{prog}-4-fim.png')
            # o "Abrir o …" marcado: a caixa de marcar tem o visto escuro dentro
            caixa = img.crop((180, 150, 200, 260))
            marcado = any(sum(p[:3]) < 200 for p in caixa.get_flattened_data())
            subprocess.run(['wineserver', '-k'], env=ENV)
            return marcado
    subprocess.run(['wineserver', '-k'], env=ENV)
    return False


def desinstalacao_pela_tela(prog, exe):
    """Abre a desinstalação, tira a foto da primeira página (a que fala dos dados) e cancela."""
    subprocess.Popen(['wine', exe], env=ENV, stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(12)
    img = foto(f'{prog}-5-desinstalar')
    subprocess.run(['wineserver', '-k'], env=ENV)
    return pagina_com_imagem(img)


def no_wine(crm, erp, fin):
    xvfb = subprocess.Popen(['Xvfb', TELA, '-screen', '0', '1024x768x24'], stdout=subprocess.DEVNULL, stderr=subprocess.DEVNULL)
    time.sleep(2)
    try:
        for f in FOTOS.glob('*.png'):
            f.unlink()
        # a primeira instalação (com a página da pasta): sem o registro da instalação anterior
        x('wine', 'reg', 'delete', 'HKCU\\Software\\Eng', '/f')
        conferir(instalar_pela_tela('crm', crm, True), '[F7-R04] Eng CRM: o fim não tem "Abrir o Eng CRM" marcado')
        conferir(desinstalacao_pela_tela('crm', str(PROGRAMAS / 'Eng/Desinstalar.exe')), '[F7-R04] Eng CRM: a desinstalação não abriu')
        x('wine', 'reg', 'delete', 'HKCU\\Software\\Eng ERP', '/f')
        conferir(instalar_pela_tela('erp', erp, True), '[F7-R04] Eng ERP: o fim não tem "Abrir o Eng ERP" marcado')
        conferir(desinstalacao_pela_tela('erp', str(PROGRAMAS / 'Eng ERP/Desinstalar.exe')), '[F7-R04] Eng ERP: a desinstalação não abriu')
        conferir(instalar_pela_tela('financeiro', fin, False), '[F7-R04] Financeiro: o fim não tem "Abrir o Eng ERP" marcado')
        conferir(desinstalacao_pela_tela('financeiro', str(PROGRAMAS / 'Eng ERP/complementos/financeiro/Desinstalar Financeiro.exe')),
                 '[F7-R04] Financeiro: a desinstalação não abriu')
        print('Wine: as fotos de cada página estão em', FOTOS)
    finally:
        xvfb.terminate()


def main():
    imagens()
    nomes()
    textos_curtos_e_etapas()
    fim_e_desinstalacao()
    if len(sys.argv) == 5 and sys.argv[1] == '--wine':
        no_wine(*sys.argv[2:])
    if erros:
        print('FALHAS:', *erros, sep='\n  ')
        sys.exit(1)
    print('instaladores: tudo conferido [F7-R01] [F7-R02] [F7-R03] [F7-R04]')


if __name__ == '__main__':
    main()
