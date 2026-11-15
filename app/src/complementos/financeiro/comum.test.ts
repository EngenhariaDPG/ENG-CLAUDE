// O saldo do título como a tela mostra.
import { describe, expect, it } from 'vitest';
import { saldo } from './comum';

describe('financeiro', () => {
  it('saldo = valor − retenções − quitado, nunca negativo', () => {
    expect(saldo({ valor: '1000.00', retencoes: '110.00', quitado: '400.00', status: 'parcial' })).toBe(490);
    expect(saldo({ valor: '500.00', retencoes: '0.00', quitado: '500.00', status: 'pago' })).toBe(0);
    expect(saldo({ valor: '500.00', retencoes: '0.00', quitado: '0.00', status: 'cancelado' })).toBe(0);
  });
});
