import { describe, expect, it } from 'vitest';
import { valoresParcelas } from './proposta';

describe('parcelas', () => {
  it('30/40/30 de 8.500 fecha o total', () => {
    const p = [30, 40, 30].map((x) => ({ percentual: x, valor: null }));
    expect(valoresParcelas(p, 8500)).toEqual([2550, 3400, 2550]);
  });
  it('terço com arredondamento na última', () => {
    const p = [33.33, 33.33, 33.34].map((x) => ({ percentual: x, valor: null }));
    const v = valoresParcelas(p, 1000);
    expect(v.reduce((a, b) => a + b, 0)).toBeCloseTo(1000, 2);
  });
  it('valor fixo e percentual juntos', () => {
    expect(valoresParcelas([{ percentual: null, valor: '500' }, { percentual: 50, valor: null }], 2000)).toEqual([500, 1000]);
  });
});
