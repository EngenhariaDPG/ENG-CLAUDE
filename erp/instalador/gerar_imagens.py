"""Imagens dos três instaladores (fase 7 do acabamento, F7-R01, docs/acabamento/fase-7.md).

Os três usam o mesmo desenho: o fundo grafite com a grade de desenho, a marca do programa no meio, o nome,
uma linha do que ele faz e a faixa de baixo na cor do programa. O cabeçalho é branco, com o nome e a marca
à direita. Só a marca e a cor mudam, porque a identidade de cada produto não muda (ADR 0011 e ADR 0040):
o cubo do Eng CRM, as camadas do Eng ERP e as camadas verdes do Financeiro, que é um complemento do ERP.

Tamanhos que o NSIS pede: boas-vindas 164 × 314 e cabeçalho 150 × 57.
Uso (na raiz): python3 erp/instalador/gerar_imagens.py
O teste [F7-R01] (`tools/ponta_a_ponta/instaladores.py`) lê o tamanho e as cores destas imagens.
"""
import io
import pathlib

import cairosvg
from PIL import Image

RAIZ = pathlib.Path(__file__).resolve().parents[2]

# o desenho comum
FUNDO = "#1e2029"
LINHA_DA_GRADE = "#272a36"
TEXTO_CLARO = "#e6e9ec"
TEXTO_APAGADO = "#a9b2bb"
TEXTO_ESCURO = "#1a1c25"

# a marca de cada programa (viewBox 184 × 184, como os ícones em app/public)
CUBO = (  # app/public/icone.svg
    '<path d="M92 14 L162 54 L92 94 L22 54 Z" fill="#e39a2f"/>'
    '<path d="M22 54 L92 94 L92 172 L22 132 Z" fill="#3fb68b"/>'
    '<path d="M162 54 L92 94 L92 172 L162 132 Z" fill="#8f7ee8"/>'
)


def camadas(escura, media, clara):
    """As três camadas do Eng ERP (app/public/icone-erp.svg), nas cores dadas."""
    return (
        f'<path d="M92 92 L164 130 L92 168 L20 130 Z" fill="{escura}"/>'
        f'<path d="M92 62 L164 100 L92 138 L20 100 Z" fill="{media}"/>'
        f'<path d="M92 32 L164 70 L92 108 L20 70 Z" fill="{clara}"/>'
    )


# cada programa: onde ficam as imagens, a marca, o nome, o que faz e a cor (a do acento da tela)
PROGRAMAS = {
    "crm": {
        "pasta": RAIZ / "installer" / "imagens",
        "marca": CUBO,
        "nome": "Eng CRM",
        "linha": "CLIENTES · FUNIL · PROPOSTAS",
        "cor": "#2fa4d9",
    },
    "erp": {
        "pasta": RAIZ / "erp" / "instalador" / "imagens",
        "marca": camadas("#3f4fc4", "#5d6ee6", "#9aa6ff"),
        "nome": "Eng ERP",
        "linha": "ORÇAMENTOS · CONTRATOS · OS",
        "cor": "#8b98ff",
    },
    "financeiro": {
        "pasta": RAIZ / "erp" / "instalador" / "imagens-financeiro",
        "marca": camadas("#23845f", "#3fb68b", "#8fdcbc"),
        "nome": "Financeiro",
        "linha": "COMPLEMENTO DO ENG ERP",
        "cor": "#3fb68b",
    },
}


def grade():
    """A grade de desenho de 16 px do fundo."""
    vert = "".join(f'<path d="M{x} 0 V314" stroke="{LINHA_DA_GRADE}"/>' for x in range(0, 165, 16))
    horiz = "".join(f'<path d="M0 {y} H164" stroke="{LINHA_DA_GRADE}"/>' for y in range(0, 315, 16))
    return vert + horiz


def boas_vindas(p):
    """A imagem da esquerda da boas-vindas e do fim (164 × 314)."""
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="164" height="314" viewBox="0 0 164 314">
<rect width="164" height="314" fill="{FUNDO}"/>{grade()}
<g transform="translate(26 62) scale(0.61)">{p["marca"]}</g>
<text x="82" y="232" text-anchor="middle" font-family="IBM Plex Sans, DejaVu Sans, sans-serif" font-size="26" font-weight="600" fill="{TEXTO_CLARO}">{p["nome"]}</text>
<text x="82" y="254" text-anchor="middle" font-family="IBM Plex Mono, DejaVu Sans Mono, monospace" font-size="8" fill="{TEXTO_APAGADO}">{p["linha"]}</text>
<rect x="0" y="306" width="164" height="8" fill="{p["cor"]}"/>
</svg>"""


def cabecalho(p):
    """A imagem do cabeçalho das outras páginas (150 × 57): o nome e a marca à direita."""
    return f"""<svg xmlns="http://www.w3.org/2000/svg" width="150" height="57" viewBox="0 0 150 57">
<rect width="150" height="57" fill="#ffffff"/>
<g transform="translate(100 6) scale(0.245)">{p["marca"]}</g>
<text x="94" y="35" text-anchor="end" font-family="IBM Plex Sans, DejaVu Sans, sans-serif" font-size="17" font-weight="600" fill="{TEXTO_ESCURO}">{p["nome"]}</text>
<rect x="0" y="53" width="150" height="4" fill="{p["cor"]}"/>
</svg>"""


def bmp(svg, destino):
    """Desenha o SVG e grava como BMP de 24 bits (o formato que o NSIS lê)."""
    png = cairosvg.svg2png(bytestring=svg.encode())
    Image.open(io.BytesIO(png)).convert("RGB").save(destino, "BMP")


def main():
    for p in PROGRAMAS.values():
        p["pasta"].mkdir(parents=True, exist_ok=True)
        bmp(boas_vindas(p), p["pasta"] / "boas-vindas.bmp")
        bmp(cabecalho(p), p["pasta"] / "cabecalho.bmp")
        print("gerei", p["pasta"].relative_to(RAIZ))


if __name__ == "__main__":
    main()
