import { describe, expect, it } from 'vitest';
import { grupos, lerDependencias, mover, mudarNivel, novaEtapa, textoDependencias, tirar } from './cronograma';
import type { Etapa } from '../../gerado/api';

function lista(): Etapa[] {
  const l: Etapa[] = [];
  for (const n of ['Campo', 'Vistoria', 'Ensaio', 'Laudo']) l.push(novaEtapa(l, n));
  return l;
}

describe('cronograma da tela', () => {
  it('escreve e lê as dependências como no MS Project', () => {
    const l = lista();
    const deps = lerDependencias('2; 3II+1 1TT-2', l, l[3].id);
    expect(deps).toEqual([
      { etapa: 2, tipo: 'ti', folga: 0 },
      { etapa: 3, tipo: 'ii', folga: 1 },
      { etapa: 1, tipo: 'tt', folga: -2 },
    ]);
    expect(textoDependencias(deps as never, l)).toBe('2;3II+1;1TT-2');
    expect(lerDependencias('9', l, 1)).toBe('Não há a linha 9');
    expect(lerDependencias('4', l, l[3].id)).toBe('A etapa não depende de si mesma');
    expect(typeof lerDependencias('2X', l, 1)).toBe('string');
  });

  it('recua, avança, move e tira', () => {
    let l = lista();
    l[2].depende_de = [{ etapa: 2, tipo: 'ti', folga: 0 }];
    expect(mudarNivel(l, 0, 1)).toBe(l); // a primeira não recua
    l = mudarNivel(l, 1, 1);
    expect(grupos(l)).toEqual([true, false, false, false]);
    l = mudarNivel(l, 2, 1);
    expect(l.map((e) => e.nivel)).toEqual([0, 1, 1, 0]);
    expect(mudarNivel(l, 2, 1).map((e) => e.nivel)).toEqual([0, 1, 2, 0]);
    expect(mover(l, 1, -1)).toBe(l); // a de nível 1 não vira a primeira
    expect(mover(l, 3, -1).map((e) => e.nome)).toEqual(['Campo', 'Vistoria', 'Laudo', 'Ensaio']);
    const t = tirar(l, 1);
    expect(t.map((e) => e.nome)).toEqual(['Campo', 'Ensaio', 'Laudo']);
    expect(t[1].depende_de).toEqual([]);
    expect(novaEtapa(l, 'Entrega', true).duracao).toBe(0);
  });
});
