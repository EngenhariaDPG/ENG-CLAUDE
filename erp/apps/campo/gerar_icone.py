"""Gera o ícone do Eng Campo (`icons/icon.png`, 1024×1024): o fundo grafite e as três camadas do Eng ERP em âmbar
(a cor do Eng Campo), o mesmo desenho dos instaladores (`erp/instalador/gerar_imagens.py`). Depois:
    python3 erp/apps/campo/gerar_icone.py && (cd erp/apps/campo && pnpm --dir ../../../app tauri icon icons/icon.png)
"""
import pathlib, sys
import cairosvg

AQUI = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(AQUI.parent.parent / 'instalador'))
from gerar_imagens import camadas  # noqa: E402

svg = (
    '<svg xmlns="http://www.w3.org/2000/svg" width="1024" height="1024" viewBox="0 0 184 184">'
    '<rect width="184" height="184" rx="36" fill="#1a1c25"/>'
    f'<g transform="translate(0 -8)">{camadas("#b8741c", "#e0932e", "#f6c46b")}</g>'
    '</svg>'
)
(AQUI / 'icons').mkdir(exist_ok=True)
cairosvg.svg2png(bytestring=svg.encode(), write_to=str(AQUI / 'icons' / 'icon.png'))
print('gerado', AQUI / 'icons' / 'icon.png')
