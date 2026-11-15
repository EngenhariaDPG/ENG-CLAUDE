"""Imagens do instalador NSIS no visual 2.5 (grafite + cubo isométrico).

Uso (na raiz): python3 tools/gerar_imagens_instalador.py
Gera installer/imagens/boas-vindas.bmp (164x314, páginas de boas-vindas e fim) e
installer/imagens/cabecalho.bmp (150x57, cabeçalho das outras páginas).
"""
import io

import cairosvg
from PIL import Image

CUBO = (
    '<path d="M92 14 L162 54 L92 94 L22 54 Z" fill="#e39a2f"/>'
    '<path d="M22 54 L92 94 L92 172 L22 132 Z" fill="#3fb68b"/>'
    '<path d="M162 54 L92 94 L92 172 L162 132 Z" fill="#8f7ee8"/>'
    '<path d="M92 14 L162 54 L162 132 L92 172 L22 132 L22 54 Z M22 54 L92 94 L162 54 M92 94 V172" '
    'fill="none" stroke="#e6e9ec" stroke-width="6" stroke-linejoin="round"/>'
)

GRADE = "".join(f'<path d="M{x} 0 V314" stroke="#2a3037"/>' for x in range(0, 165, 16)) + "".join(
    f'<path d="M0 {y} H164" stroke="#2a3037"/>' for y in range(0, 315, 16)
)

BOAS_VINDAS = f"""<svg xmlns="http://www.w3.org/2000/svg" width="164" height="314" viewBox="0 0 164 314">
<rect width="164" height="314" fill="#20252b"/>{GRADE}
<g fill="none" stroke="#5b646e" stroke-dasharray="4 4"><path d="M82 30 V70 M20 236 L46 222 M144 236 L118 222"/></g>
<g transform="translate(26 70) scale(0.61)">{CUBO}</g>
<text x="82" y="232" text-anchor="middle" font-family="IBM Plex Sans, DejaVu Sans, sans-serif" font-size="30" font-weight="600" fill="#e6e9ec">Eng</text>
<text x="82" y="254" text-anchor="middle" font-family="IBM Plex Mono, DejaVu Sans Mono, monospace" font-size="9" fill="#a9b2bb">COMERCIAL · TÉCNICO · GESTÃO</text>
<rect x="0" y="310" width="164" height="4" fill="#2fa4d9"/>
</svg>"""

CABECALHO = f"""<svg xmlns="http://www.w3.org/2000/svg" width="150" height="57" viewBox="0 0 150 57">
<rect width="150" height="57" fill="#ffffff"/>
<g transform="translate(98 6) scale(0.245)">{CUBO}</g>
<text x="92" y="35" text-anchor="end" font-family="IBM Plex Sans, DejaVu Sans, sans-serif" font-size="20" font-weight="600" fill="#1b1f24">Eng</text>
</svg>"""


def bmp(svg, destino):
    png = cairosvg.svg2png(bytestring=svg.encode())
    Image.open(io.BytesIO(png)).convert("RGB").save(destino, "BMP")


bmp(BOAS_VINDAS, "installer/imagens/boas-vindas.bmp")
bmp(CABECALHO, "installer/imagens/cabecalho.bmp")
