"""Gera `erp/crates/inspecao-base/src/pdf/metricas.rs`: a largura de cada letra da Helvetica, da Times e da Courier
(as fontes que todo leitor de PDF já tem, sem embutir) na codificação WinAnsi (cp1252, os acentos do português),
em milésimos do tamanho da letra. O relatório de inspeção (fase 8) usa para quebrar as linhas.

Fonte dos números: os arquivos AFM da Adobe que vêm com o matplotlib. Rodar de novo só se mudar a fonte:
    python3 tools/gerar_metricas_pdf.py
"""
import pathlib, re
from fontTools.agl import UV2AGL

AFM = pathlib.Path('/usr/local/lib/python3.13/dist-packages/matplotlib/mpl-data/fonts/pdfcorefonts')
SAIDA = pathlib.Path(__file__).resolve().parent.parent / 'erp/crates/inspecao-base/src/pdf/metricas.rs'


def larguras(arquivo):
    """Nome do glifo → largura, do AFM."""
    tabela = {}
    for linha in (AFM / arquivo).read_text(encoding='latin-1').splitlines():
        m = re.match(r'C -?\d+ ; WX (\d+) ; N (\S+) ;', linha)
        if m:
            tabela[m.group(2)] = int(m.group(1))
    return tabela


def por_byte(tabela):
    """A largura de cada byte 32..=255 do cp1252 (byte sem letra = a largura do espaço)."""
    saida = []
    for b in range(32, 256):
        try:
            nome = UV2AGL[ord(bytes([b]).decode('cp1252'))]
        except (UnicodeDecodeError, KeyError):
            nome = 'space'
        saida.append(tabela.get(nome, tabela['space']))
    return saida


def bloco(nome, valores):
    linhas = [', '.join(str(v) for v in valores[i:i + 16]) for i in range(0, len(valores), 16)]
    corpo = ',\n    '.join(linhas)
    return f'pub const {nome}: [u16; 224] = [\n    {corpo},\n];\n'


texto = ('//! Larguras da Helvetica, da Times e da Courier (normal e negrito) em WinAnsi (cp1252), bytes 32 a 255, em\n'
         '//! milésimos do tamanho da letra. Gerado por `tools/gerar_metricas_pdf.py` a partir dos AFM da Adobe: não edite à mão.\n'
         '//! A Times e a Courier entraram na fase 11 (F11-R03: a fonte do relatório).\n\n'
         '/// Helvetica (texto normal).\n' + bloco('HELVETICA', por_byte(larguras('Helvetica.afm'))) +
         '\n/// Helvetica-Bold (negrito).\n' + bloco('HELVETICA_NEGRITO', por_byte(larguras('Helvetica-Bold.afm'))) +
         '\n/// Times-Roman.\n' + bloco('TIMES', por_byte(larguras('Times-Roman.afm'))) +
         '\n/// Times-Bold.\n' + bloco('TIMES_NEGRITO', por_byte(larguras('Times-Bold.afm'))) +
         '\n/// Courier.\n' + bloco('COURIER', por_byte(larguras('Courier.afm'))) +
         '\n/// Courier-Bold.\n' + bloco('COURIER_NEGRITO', por_byte(larguras('Courier-Bold.afm'))))
SAIDA.write_text(texto, encoding='utf-8')
print('gerado', SAIDA)
