import { describe, expect, it } from 'vitest';
import type { SetorDaCidade } from '$lib/tipos';
import { ordenarSetores, taxaPorMil } from './setores';

const s = (cnae: string, vinculos: number, acidentes: number, saldo = 0): SetorDaCidade => ({
  cnae, descricao: null, estabelecimentos: 1, vinculos, saldo_12_meses: saldo, acidentes, obitos: 0,
});

describe('[F24-R06] painel dos setores da cidade', () => {
  const l = [s('4120', 2000, 30, 50), s('5611', 3000, 6, -20), s('8411', 10, 4), s('1011', 400, 12, 5)];

  it('a taxa por mil empregados só vale com empregados bastante', () => {
    expect(taxaPorMil(l[0])).toBe(15);
    expect(taxaPorMil(l[2])).toBeNull();
    expect(taxaPorMil(s('1', 100, 0))).toBeNull();
  });

  it('cada aba ordena pelo seu número e só mostra quem tem ele', () => {
    expect(ordenarSetores(l, 'empregados').map((x) => x.cnae)).toEqual(['5611', '4120', '1011', '8411']);
    expect(ordenarSetores(l, 'acidentes').map((x) => x.cnae)).toEqual(['4120', '1011', '5611', '8411']);
    expect(ordenarSetores(l, 'taxa').map((x) => x.cnae)).toEqual(['1011', '4120', '5611']);
    expect(ordenarSetores(l, 'crescendo').map((x) => x.cnae)).toEqual(['4120', '1011']);
  });
});
