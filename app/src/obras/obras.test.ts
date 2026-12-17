import { describe, expect, it } from 'vitest';
import type { Obra } from './gerado/api';
import { alternar, area, estadoDa, faixaDa, linkDaObra, mover, recorteDo, rotuloDaFaixa } from './obras';

const obra = (o: Partial<Obra> = {}): Obra => ({
  cno: '900000000001', situacao: 'ativa', qualificacao: 'Construtora', cnaes: [], aproximado: false, nova: false, sumiu: false,
  marcacao: { visitada: false }, ...o,
});

describe('JF Obras: regras da tela', () => {
  it('o estado segue a prioridade: descartada, interesse, visitada, nova', () => {
    expect(estadoDa(obra({ nova: true, marcacao: { visitada: true, interesse: 'descartada' } }))).toBe('descartada');
    expect(estadoDa(obra({ marcacao: { visitada: true, interesse: 'interesse' } }))).toBe('interesse');
    expect(estadoDa(obra({ nova: true, marcacao: { visitada: true } }))).toBe('visitada');
    expect(estadoDa(obra({ nova: true }))).toBe('nova');
    expect(estadoDa(obra())).toBe('a_visitar');
  });

  it('a seleção e a ordem da rota', () => {
    expect(alternar(['a', 'b'], 'c')).toEqual(['a', 'b', 'c']);
    expect(alternar(['a', 'b'], 'a')).toEqual(['b']);
    expect(mover(['a', 'b', 'c'], 2, -1)).toEqual(['a', 'c', 'b']);
    expect(mover(['a', 'b'], 0, -1)).toEqual(['a', 'b']);
  });

  it('a área e o link do Maps (pelo ponto ou pelo endereço)', () => {
    expect(area(obra({ area: 1500.5, unidade: 'M2' }))).toBe('1.501 m²');
    expect(linkDaObra(obra({ lat: -21.7, lon: -43.35 }))).toContain('query=-21.700000,-43.350000');
    expect(linkDaObra(obra({ lat: -21.7, lon: -43.35, aproximado: true, endereco: 'RUA X, 10', municipio: 'JUIZ DE FORA', uf: 'MG' })))
      .toContain('RUA%20X%2C%2010%2C%20JUIZ%20DE%20FORA%2C%20MG');
  });

  it('as faixas de tamanho pela área e o recorte de cada uma', () => {
    const faixas = [{ nome: 'Pequena', ate: 500 }, { nome: 'Média', ate: 2000 }, { nome: 'Grande', ate: null }];
    expect([faixaDa(500, faixas), faixaDa(500.5, faixas), faixaDa(90000, faixas), faixaDa(null, faixas)]).toEqual(['Pequena', 'Média', 'Grande', null]);
    expect(rotuloDaFaixa(faixas, 0)).toBe('Pequena (até 500 m²)');
    expect(rotuloDaFaixa(faixas, 1)).toBe('Média (500 a 2.000 m²)');
    expect(rotuloDaFaixa(faixas, 2)).toBe('Grande (acima de 2.000 m²)');
    expect(recorteDo({ modo: 'faixa', faixa: 1 }, faixas)).toEqual({ acima_de: 500, ate: 2000 });
    expect(recorteDo({ modo: 'livre', acima_de: null, ate: 800 }, faixas)).toEqual({ acima_de: null, ate: 800 });
    expect(recorteDo({ modo: 'livre', acima_de: null, ate: null }, faixas)).toBeNull();
    expect(recorteDo({ modo: 'todos' }, faixas)).toBeNull();
  });
});
