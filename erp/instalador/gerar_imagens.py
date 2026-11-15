"""Imagens do instalador do Eng ERP (ADR 0040): o mesmo visual do instalador do Comercial
(grafite + grade de desenho), com as camadas e o acento índigo do ERP.

Uso (na raiz): python3 erp/instalador/gerar_imagens.py
Gera erp/instalador/imagens/boas-vindas.bmp (164x314) e cabecalho.bmp (150x57).
"""
import io

import cairosvg
from PIL import Image

# o ícone do ERP: três camadas (app/public/icone-erp.svg)
CAMADAS = (
    '<path d="M92 92 L164 130 L92 168 L20 130 Z" fill="#3f4fc4"/>'
    '<path d="M92 62 L164 100 L92 138 L20 100 Z" fill="#5d6ee6"/>'
    '<path d="M92 32 L164 70 L92 108 L20 70 Z" fill="#9aa6ff"/>'
)

GRADE = "".join(f'<path d="M{x} 0 V314" stroke="#272a36"/>' for x in range(0, 165, 16)) + "".join(
    f'<path d="M0 {y} H164" stroke="#272a36"/>' for y in range(0, 315, 16)
)

BOAS_VINDAS = f"""<svg xmlns="http://www.w3.org/2000/svg" width="164" height="314" viewBox="0 0 164 314">
<rect width="164" height="314" fill="#1e2029"/>{GRADE}
<g transform="translate(26 62) scale(0.61)">{CAMADAS}</g>
<text x="82" y="232" text-anchor="middle" font-family="IBM Plex Sans, DejaVu Sans, sans-serif" font-size="28" font-weight="600" fill="#e6e9ec">Eng ERP</text>
<text x="82" y="254" text-anchor="middle" font-family="IBM Plex Mono, DejaVu Sans Mono, monospace" font-size="8.5" fill="#a9b2bb">ORÇAMENTOS · CONTRATOS · OS</text>
<rect x="0" y="310" width="164" height="4" fill="#8b98ff"/>
</svg>"""

CABECALHO = f"""<svg xmlns="http://www.w3.org/2000/svg" width="150" height="57" viewBox="0 0 150 57">
<rect width="150" height="57" fill="#ffffff"/>
<g transform="translate(100 6) scale(0.245)">{CAMADAS}</g>
<text x="94" y="35" text-anchor="end" font-family="IBM Plex Sans, DejaVu Sans, sans-serif" font-size="18" font-weight="600" fill="#1a1c25">Eng ERP</text>
</svg>"""


def bmp(svg, destino):
    png = cairosvg.svg2png(bytestring=svg.encode())
    Image.open(io.BytesIO(png)).convert("RGB").save(destino, "BMP")


bmp(BOAS_VINDAS, "erp/instalador/imagens/boas-vindas.bmp")
bmp(CABECALHO, "erp/instalador/imagens/cabecalho.bmp")
