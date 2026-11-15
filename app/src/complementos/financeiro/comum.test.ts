// O que as telas do Financeiro calculam sozinhas: o saldo do título, os meses, o percentual das
// tabelas fiscais e os links de cobrança.
import { describe, expect, it } from 'vitest';
import { diaUm, linkEmail, linkWhatsapp, mesPassado, percentual, saldo } from './comum';

describe('financeiro', () => {
  it('saldo = valor − retenções − quitado, nunca negativo', () => {
    expect(saldo({ valor: '1000.00', retencoes: '110.00', quitado: '400.00', status: 'parcial' })).toBe(490);
    expect(saldo({ valor: '500.00', retencoes: '0.00', quitado: '500.00', status: 'pago' })).toBe(0);
    expect(saldo({ valor: '500.00', retencoes: '0.00', quitado: '0.00', status: 'cancelado' })).toBe(0);
  });

  it('meses e percentuais', () => {
    expect(diaUm('2026-11')).toBe('2026-11-01');
    expect(mesPassado(new Date(2026, 0, 15))).toBe('2025-12');
    expect(percentual('11.2')).toBe('11,20 %');
    expect(percentual('3.2')).toBe('3,20 %');
    expect(percentual('16.125')).toBe('16,125 %');
  });

  it('links de cobrança com a mensagem pronta', () => {
    expect(linkWhatsapp('Olá! R$ 1.800,00')).toBe('https://wa.me/?text=Ol%C3%A1!%20R%24%201.800%2C00');
    expect(linkEmail('Pagamento', 'a & b')).toBe('mailto:?subject=Pagamento&body=a%20%26%20b');
  });
});
