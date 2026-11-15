// Roteador por hash (#/empresas/12). Funciona igual no Tauri e no navegador.

function ler(): string {
  const h = typeof location !== 'undefined' ? location.hash.replace(/^#/, '') : '';
  return h || '/';
}

const estado = $state({ caminho: ler() });

if (typeof window !== 'undefined') {
  window.addEventListener('hashchange', () => {
    estado.caminho = ler();
  });
}

export const rota = {
  get caminho() {
    return estado.caminho;
  },
  get partes(): string[] {
    return estado.caminho.split('?')[0].split('/').filter(Boolean);
  },
  get consulta(): URLSearchParams {
    return new URLSearchParams(estado.caminho.split('?')[1] ?? '');
  },
};

export function ir(caminho: string) {
  if (ler() === caminho) return;
  location.hash = caminho;
}

export function voltar() {
  history.back();
}
