import { describe, expect, it } from 'vitest';
import { faixaDe, novaFaixa, numeroDigitado, recorteDa, rotuloDaFaixa } from './faixas';

const faixas = [{ nome: 'Pequena', ate: 500 }, { nome: 'Média', ate: 2000 }, { nome: 'Grande', ate: null }];

describe('[F25-R01] [F25-R02] faixas com nome', () => {
  it('a faixa do valor, o rótulo e o recorte', () => {
    expect([faixaDe(500, faixas), faixaDe(500.5, faixas), faixaDe(9e9, faixas), faixaDe(null, faixas)]).toEqual(['Pequena', 'Média', 'Grande', null]);
    expect(rotuloDaFaixa(faixas, 1, 'm²')).toBe('Média (500 a 2.000 m²)');
    expect(rotuloDaFaixa(faixas, 0, '', 'R$ ')).toBe('Pequena (até R$ 500)');
    expect(recorteDa({ modo: 'faixa', faixa: 2 }, faixas)).toEqual({ acima_de: 2000, ate: null });
    expect(recorteDa({ modo: 'livre', acima_de: null, ate: null }, faixas)).toBeNull();
  });

  it('faixa nova e número digitado', () => {
    expect(novaFaixa(faixas, 1000).map((f) => f.ate)).toEqual([500, 2000, 4000, null]);
    expect([numeroDigitado('1.500'), numeroDigitado('1500,5'), numeroDigitado(''), numeroDigitado('x')]).toEqual([1500, 1500.5, null, null]);
  });
});
