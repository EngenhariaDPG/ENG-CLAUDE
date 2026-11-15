"""Gera os ícones da suíte Eng (2.5, visual "mesa de desenho"): SVG, PNG e ICO.

Uso (na raiz do repositório): python3 tools/gerar_icones.py

Cada programa é um símbolo de desenho técnico numa placa de grafite com a margem da prancha:
  Eng (lançador)  cubo isométrico, uma face por programa
  Eng Comercial   mira de captura do CAD
  Eng Técnico     corte de perfil I hachurado com cota
  Eng Gestão      cronograma com a linha de hoje
  Eng Campo       prancheta com o visto (Android)
  Eng Project     barras ligadas por dependências e o marco da entrega
  Eng BI          colunas crescentes com a linha da tendência
  Eng Fluxos      gatilho → decisão → ação ligados por setas
  Eng Servidor    cubo em arame (cinza)
Até 32 px usa a versão simplificada (sem margem, hachura e cota). Também copia os ícones para
apps/comercial/icons e app/public/icones.
"""
import io
import os
import shutil

import cairosvg
from PIL import Image

OUT = "assets/icones"
SIZES = [16, 24, 32, 48, 64, 128, 256, 512]
ICO = [16, 24, 32, 48, 64, 128, 256]

GRAFITE = "#262b31"
MARGEM = "#454d56"
TRACO = "#e6e9ec"
AZUL, AMBAR, VERDE, VIOLETA, CINZA = "#2fa4d9", "#e39a2f", "#3fb68b", "#8f7ee8", "#a9b2bb"
OURO = "#f2c811"
CIANO = "#2fc3b5"


def placa(miolo, margem=True):
    m = f'<rect x="12" y="12" width="160" height="160" fill="none" stroke="{MARGEM}" stroke-width="1.5"/>' if margem else ""
    return f'<rect x="2" y="2" width="180" height="180" rx="10" fill="{GRAFITE}"/>{m}{miolo}'


def cubo(cores, contorno=True, larga=False):
    t, e, d = cores
    if larga:
        topo, esq, dir_ = "M92 14 L162 54 L92 94 L22 54 Z", "M22 54 L92 94 L92 172 L22 132 Z", "M162 54 L92 94 L92 172 L162 132 Z"
        arestas = "M92 14 L162 54 L162 132 L92 172 L22 132 L22 54 Z M22 54 L92 94 L162 54 M92 94 V172"
    else:
        topo, esq, dir_ = "M92 34 L144 64 L92 94 L40 64 Z", "M40 64 L92 94 L92 152 L40 122 Z", "M144 64 L92 94 L92 152 L144 122 Z"
        arestas = "M92 34 L144 64 L144 122 L92 152 L40 122 L40 64 Z M40 64 L92 94 L144 64 M92 94 V152"
    s = f'<path d="{topo}" fill="{t}"/><path d="{esq}" fill="{e}"/><path d="{dir_}" fill="{d}"/>'
    if contorno:
        s += f'<path d="{arestas}" fill="none" stroke="{TRACO}" stroke-width="{6 if larga else 3}" stroke-linejoin="round"/>'
    return s


HACHURA = (
    f'<defs><pattern id="h" width="10" height="10" patternUnits="userSpaceOnUse" patternTransform="rotate(45)">'
    f'<path d="M0 0 V10" stroke="{VERDE}" stroke-width="3"/></pattern></defs>'
)

GRANDE = {
    "eng-lancador": placa(cubo((AMBAR, VERDE, VIOLETA))),
    "eng-comercial": placa(
        f'<g fill="none" stroke="{AMBAR}" stroke-width="5"><circle cx="92" cy="92" r="44"/>'
        f'<rect x="80" y="80" width="24" height="24"/></g>'
        f'<path d="M92 28 V70 M92 114 V156 M28 92 H70 M114 92 H156" stroke="{TRACO}" stroke-width="3"/>'
        f'<circle cx="92" cy="92" r="4" fill="{TRACO}"/>'
    ),
    "eng-servidor": placa(
        f'<path d="M92 34 L144 64 L144 122 L92 152 L40 122 L40 64 Z M40 64 L92 94 L144 64 M92 94 V152" '
        f'fill="none" stroke="{CINZA}" stroke-width="4" stroke-linejoin="round"/>'
        f'<circle cx="92" cy="94" r="8" fill="{AZUL}"/>'
    ),
}

PEQUENO = {
    "eng-lancador": cubo((AMBAR, VERDE, VIOLETA), contorno=False, larga=True),
    "eng-comercial": f'<rect x="2" y="2" width="180" height="180" rx="20" fill="{GRAFITE}"/>'
    f'<circle cx="92" cy="92" r="52" fill="none" stroke="{AMBAR}" stroke-width="22"/>'
    f'<path d="M92 20 V164 M20 92 H164" stroke="{TRACO}" stroke-width="12"/>',
    "eng-servidor": f'<rect x="2" y="2" width="180" height="180" rx="20" fill="{GRAFITE}"/>'
    f'<path d="M92 26 L152 60 L152 124 L92 158 L32 124 L32 60 Z M32 60 L92 94 L152 60 M92 94 V158" '
    f'fill="none" stroke="{CINZA}" stroke-width="12" stroke-linejoin="round"/>',
}

# onde cada ícone também vai: pasta do programa Tauri e nome na tela (2.22, ADR 0025: só o Comercial,
# que é o Eng.exe; o cubo do Eng fica no instalador e no navegador)
DESTINOS = {
    "eng-lancador": (None, "eng.png"),
    "eng-comercial": ("apps/comercial/icons", "comercial.png"),
    "eng-servidor": (None, None),
}


def svg(miolo):
    return f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 184 184">{miolo}</svg>\n'


def png(s, tam):
    data = cairosvg.svg2png(bytestring=s.encode(), output_width=tam, output_height=tam)
    return Image.open(io.BytesIO(data)).convert("RGBA")


def main():
    for slug, miolo in GRANDE.items():
        pasta = os.path.join(OUT, slug)
        os.makedirs(pasta, exist_ok=True)
        grande, pequeno = svg(miolo), svg(PEQUENO[slug])
        with open(os.path.join(pasta, f"{slug}.svg"), "w") as f:
            f.write(grande)
        with open(os.path.join(pasta, f"{slug}-pequeno.svg"), "w") as f:
            f.write(pequeno)
        imgs = {t: png(pequeno if t <= 32 else grande, t) for t in SIZES}
        for t, im in imgs.items():
            im.save(os.path.join(pasta, f"{slug}-{t}.png"))
        ico = os.path.join(pasta, f"{slug}.ico")
        imgs[ICO[-1]].save(ico, sizes=[(t, t) for t in ICO], append_images=[imgs[t] for t in ICO[:-1]])
        destino, publico = DESTINOS[slug]
        if destino and os.path.isdir(destino):
            imgs[32].save(os.path.join(destino, "32x32.png"))
            imgs[128].save(os.path.join(destino, "128x128.png"))
            imgs[256].save(os.path.join(destino, "128x128@2x.png"))
            imgs[512].save(os.path.join(destino, "icon.png"))
            shutil.copy(ico, os.path.join(destino, "icon.ico"))
        if publico:
            imgs[128].save(os.path.join("app/public/icones", publico))


if __name__ == "__main__":
    main()
