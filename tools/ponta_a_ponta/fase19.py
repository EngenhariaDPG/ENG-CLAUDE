# Ponta a ponta da fase 19 (docs/acabamento/fase-19.md): os ícones próprios com a política de segurança dos apps.
#   [F19-R03] o Eng Campo servido com a CSP do Tauri (com nonce no style-src, o que anula o 'unsafe-inline' para a
#             tag <style> criada na hora): cada ícone da tela inicial aparece com a cor da área, no fundo e no traço.
#             Foi o defeito do Eng Campo 1.9.0 no Galaxy A57 (12/12): os ícones sumiram.
#
# Como rodar: (cd app && pnpm build:campo) && python3 tools/ponta_a_ponta/fase19.py
import os, subprocess, sys
from playwright.sync_api import sync_playwright

AQUI = os.path.dirname(os.path.abspath(__file__))
erros = []


def conferir(cond, msg):
    if not cond:
        erros.append(msg)
        print('  FALHOU:', msg)


def main():
    servidor = subprocess.Popen([sys.executable, os.path.join(AQUI, 'servir_csp.py'), 'app/dist-campo'])
    try:
        with sync_playwright() as p:
            b = p.chromium.launch()
            cel = b.new_page(viewport={'width': 390, 'height': 844}, device_scale_factor=2)
            cel.wait_for_timeout(800)
            cel.goto('http://127.0.0.1:8795/campo.html')
            cel.locator('[data-comecar-sem-computador]').click()
            cel.locator('[data-inicio]').wait_for(timeout=15000)
            cores = cel.evaluate("""() => [...document.querySelectorAll('.icone-app')].map((e) =>
                [e.dataset.iconeApp, getComputedStyle(e).backgroundColor, getComputedStyle(e).color])""")
            conferir(len(cores) == 7, f'[F19-R03] os sete ícones: {len(cores)}')
            sem_cor = [c[0] for c in cores if c[1] in ('rgba(0, 0, 0, 0)', 'transparent') or c[2] == 'rgb(0, 0, 0)']
            conferir(not sem_cor, f'[F19-R03] ícones sem a cor da área com a CSP do Tauri: {sem_cor}')
            print('Ícones com a CSP do Tauri:', len(cores), 'com cor')
            b.close()
    finally:
        servidor.terminate()
    print('\nfase19.py:', 'OK' if not erros else f'{len(erros)} falha(s)')
    sys.exit(1 if erros else 0)


if __name__ == '__main__':
    main()
