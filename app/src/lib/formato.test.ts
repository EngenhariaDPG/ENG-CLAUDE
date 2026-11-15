import { describe, expect, it } from 'vitest';
import {
  cnpj,
  data,
  decimalParaInput,
  diasAte,
  mascaraCnpj,
  mascaraTelefone,
  moeda,
  paraDecimal,
  somarDias,
  telefone,
} from './formato';
import { ESTAGIOS, mesExtenso, ORIGENS_COMERCIAIS, pct, rotulo } from './formato';

describe('formato', () => {
  it('moeda em reais', () => {
    expect(moeda('1234.5')).toBe('R$ 1.234,50');
    expect(moeda(null)).toBe('—');
    expect(moeda('abc')).toBe('—');
  });

  it('datas', () => {
    expect(data('2026-10-13')).toBe('13/10/2026');
    expect(data('2026-10-13T09:30:00')).toBe('13/10/2026');
    expect(somarDias('2026-12-30', 3)).toBe('2027-01-02');
    expect(diasAte(somarDias(new Date().toISOString().slice(0, 10), 0))).toBeTypeOf('number');
  });

  it('cnpj e telefone', () => {
    expect(cnpj('11222333000181')).toBe('11.222.333/0001-81');
    expect(mascaraCnpj('112223330001811234')).toBe('11.222.333/0001-81');
    expect(mascaraCnpj('11222')).toBe('11.222');
    expect(telefone('32991234567')).toBe('(32) 99123-4567');
    expect(mascaraTelefone('3232151234')).toBe('(32) 3215-1234');
  });

  it('entrada decimal brasileira', () => {
    expect(paraDecimal('1.234,56')).toBe('1234.56');
    expect(paraDecimal('R$ 4.800')).toBe('4800');
    expect(paraDecimal('1234.56')).toBe('1234.56');
    expect(paraDecimal('2,5')).toBe('2.5');
    expect(paraDecimal('')).toBeNull();
    expect(paraDecimal('dez')).toBeNull();
    expect(decimalParaInput('1234.5')).toBe('1.234,50');
  });
});

import { cnae, duracao, tamanho, tomNota } from './formato';

describe('campanhas', () => {
  it('formata CNAE com zero à esquerda', () => {
    expect(cnae(4120400)).toBe('4120-4/00');
    expect(cnae(111301)).toBe('0111-3/01');
  });
  it('tamanho, duração e cor da nota', () => {
    expect(tamanho(1.5 * 1024 ** 3)).toBe('1,5 GB');
    expect(tamanho(300 * 1024 ** 2)).toBe('300 MB');
    expect(duracao(45)).toBe('45 s');
    expect(duracao(3900)).toBe('1 h 5 min');
    expect(tomNota(80)).toBe('verde');
    expect(tomNota(55)).toBe('azul');
    expect(tomNota(10)).toBe('vermelho');
    expect(tomNota(null)).toBe('cinza');
  });
  it('percentual, mês e rótulos novos', () => {
    expect(pct(12.5)).toBe('12,5%');
    expect(pct(null)).toBe('—');
    expect(mesExtenso('2026-10')).toBe('outubro de 2026');
    expect(rotulo(ORIGENS_COMERCIAIS, 'procura')).toBe('Cliente procurou');
    expect(rotulo(ESTAGIOS, 'visita_tecnica')).toBe('Visita técnica');
  });
});

import { cnpj as fmtCnpj2, cnpjValido, mascaraCnpj as mascara2 } from './formato';
describe('CNPJ alfanumérico', () => {
  it('valida e formata', () => {
    expect(cnpjValido('12.ABC.345/01DE-35')).toBe(true);
    expect(cnpjValido('12abc34501de35')).toBe(true);
    expect(cnpjValido('12.ABC.345/01DE-36')).toBe(false);
    expect(cnpjValido('11.222.333/0001-81')).toBe(true);
    expect(fmtCnpj2('12abc34501de35')).toBe('12.ABC.345/01DE-35');
    expect(mascara2('12abc345')).toBe('12.ABC.345');
  });
});
