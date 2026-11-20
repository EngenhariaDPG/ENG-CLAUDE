// O que as telas do Financeiro calculam sozinhas: o saldo do título, os meses, o percentual das
// tabelas fiscais e os links de cobrança.
import { describe, expect, it } from 'vitest';
import { abasDoFinanceiro, DENTRO, destinoDe, diaUm, linkEmail, linkWhatsapp, mesPassado, percentual, saldo } from './comum';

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

describe('as abas do Financeiro 1.4', () => {
  it('[F3-R11] seis abas, Relatórios com impostos, DRE e contador, despesas fixas em A pagar', () => {
    expect(abasDoFinanceiro(true).map((a) => a.rotulo)).toEqual(['Resumo', 'A receber', 'A pagar', 'Conciliação', 'Cobrança', 'Relatórios']);
    expect(DENTRO.relatorios.map((a) => a.id)).toEqual(['impostos', 'dre', 'contador']);
    expect(destinoDe('fixas', true)).toEqual(['pagar', 'fixas']);
    expect(destinoDe('dre', true)).toEqual(['relatorios', 'dre']);
    expect(destinoDe('receber', true)).toEqual(['receber', '']);
  });

  it('[F3-R12] contas e plano de contas: nas Configurações do ERP 1.5, na aba Cadastros do ERP antigo', () => {
    expect(destinoDe('contas', true)).toBeNull();
    expect(abasDoFinanceiro(false).map((a) => a.id)).toContain('cadastros');
    expect(destinoDe('categorias', false)).toEqual(['cadastros', 'categorias']);
  });
});
