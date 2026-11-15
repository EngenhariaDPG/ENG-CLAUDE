// As contas da tela do contrato que não passam pelo servidor: dividir em parcelas e somar meses.
import { describe, expect, it } from 'vitest';
import { dividir, somarMeses } from './comum';

describe('contrato', () => {
  it('soma meses e cai no último dia do mês curto', () => {
    expect(somarMeses('2026-01-31', 1)).toBe('2026-02-28');
    expect(somarMeses('2026-11-10', 3)).toBe('2027-02-10');
  });

  it('divide em parcelas iguais com os centavos na primeira', () => {
    const p = dividir(1000, 3, '2026-11-10');
    expect(p.map((x) => x.valor)).toEqual(['333.34', '333.33', '333.33']);
    expect(p.map((x) => x.vencimento)).toEqual(['2026-11-10', '2026-12-10', '2027-01-10']);
    expect(p[1].descricao).toBe('Parcela 2 de 3');
    expect(dividir(500, 1, null)).toEqual([{ descricao: 'Parcela única', valor: '500.00', vencimento: null }]);
  });
});
