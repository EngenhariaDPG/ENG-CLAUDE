"""Gera `erp/crates/equipamentos/src/pdf/metricas.rs`: a largura de cada letra da Helvetica e da Helvetica-Bold
(as fontes que todo leitor de PDF já tem, sem embutir) na codificação WinAnsi (cp1252, os acentos do português),
em milésimos do tamanho da letra. O relatório de inspeção (fase 8) usa para quebrar as linhas.

Fonte dos números: os arquivos AFM da Adobe que vêm com o matplotlib. Rodar de novo só se mudar a fonte:
    python3 tools/gerar_metricas_pdf.py
"""
import pathlib, re
from fontTools.agl import UV2AGL

AFM = pathlib.Path('/usr/local/lib/python3.13/dist-packages/matplotlib/mpl-data/fonts/pdfcorefonts')
SAIDA = pathlib.Path(__file__).resolve().parent.parent / 'erp/crates/equipamentos/src/pdf/metricas.rs'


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


texto = ('//! Larguras da Helvetica e da Helvetica-Bold em WinAnsi (cp1252), bytes 32 a 255, em milésimos do\n'
         '//! tamanho da letra. Gerado por `tools/gerar_metricas_pdf.py` a partir dos AFM da Adobe: não edite à mão.\n\n'
         '/// Helvetica (texto normal).\n' + bloco('HELVETICA', por_byte(larguras('Helvetica.afm'))) +
         '\n/// Helvetica-Bold (negrito).\n' + bloco('HELVETICA_NEGRITO', por_byte(larguras('Helvetica-Bold.afm'))))
SAIDA.write_text(texto, encoding='utf-8')
print('gerado', SAIDA)
