// A navegação do Eng Campo (fase 15): a pilha de telas ligada ao histórico. O histórico do navegador é simulado.
import { beforeAll, describe, expect, it, vi } from 'vitest';

/** Um histórico mínimo: pushState empilha; back e go disparam o popstate com o estado de lá. */
function historicoFalso() {
  const entradas: unknown[] = [null];
  let pos = 0;
  const ouvintes: ((e: { state: unknown }) => void)[] = [];
  const disparar = () => setTimeout(() => ouvintes.forEach((f) => f({ state: entradas[pos] })), 0);
  vi.stubGlobal('history', {
    replaceState: (s: unknown) => (entradas[pos] = s),
    pushState: (s: unknown) => { entradas.splice(pos + 1); entradas.push(s); pos++; },
    back: () => { pos = Math.max(0, pos - 1); disparar(); },
    go: (d: number) => { pos = Math.max(0, pos + d); disparar(); },
  });
  vi.stubGlobal('window', { addEventListener: (_: string, f: (e: { state: unknown }) => void) => ouvintes.push(f), scrollTo: () => {} });
}

beforeAll(historicoFalso);

describe('a navegação do Eng Campo (fase 15)', () => {
  it('[F15-R01] abre na tela inicial; o voltar volta uma tela; o início volta tudo', async () => {
    const n = await import('./navegacao.svelte');
    n.ligarHistorico();
    expect(n.atual()).toEqual({ nome: 'inicio' });
    n.ir({ nome: 'clientes' });
    n.ir({ nome: 'cliente', id: 5 });
    n.ir({ nome: 'cliente-form', id: 5 });
    expect(n.nav.pilha).toHaveLength(4);
    n.voltar();
    await new Promise((r) => setTimeout(r, 5));
    expect(n.atual()).toEqual({ nome: 'cliente', id: 5 });
    // o formulário salvo vira a ficha, sem passar pelo formulário no voltar
    n.ir({ nome: 'obra-form', id: null });
    n.trocar({ nome: 'obra', id: -9 });
    expect(n.atual()).toEqual({ nome: 'obra', id: -9 });
    await n.inicio();
    expect(n.nav.pilha).toEqual([{ nome: 'inicio' }]);
    expect(n.TITULO.inspecoes).toBe('Inspeções');
  });
});
