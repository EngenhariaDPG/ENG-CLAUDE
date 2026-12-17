import { describe, expect, it } from 'vitest';
import { aplicarFaixaDeCapital, perfilDosFiltros, perfilParaFiltros, perfilVazio } from './perfil';

describe('[F25-R02] o perfil das empresas', () => {
  it('vazio não filtra nada', () => {
    const f = perfilParaFiltros(perfilVazio());
    expect(f).toEqual({
      contato: null, idade_min_anos: null, idade_max_anos: null, capital_min: null, capital_max: null,
      estabelecimentos_min: null, estabelecimentos_max: null, naturezas: [], bairros: null, cep_prefixo: null,
    });
  });

  it('os textos digitados viram filtros e voltam iguais', () => {
    const p = { ...perfilVazio(), capital_min: '50.000', capital_max: '1.000.000,50', estab_min: '2', cep: '36.010-', naturezas: ['sa'], bairros: ' Centro ' };
    const f = perfilParaFiltros(p);
    expect([f.capital_min, f.capital_max, f.estabelecimentos_min, f.cep_prefixo, f.bairros]).toEqual(['50000', '1000000.5', 2, '36010', 'Centro']);
    expect(perfilDosFiltros(f).capital_max).toBe('1000000,5');
    expect(perfilParaFiltros(perfilDosFiltros(f)).capital_max).toBe('1000000.5');
  });

  it('aceita número ou null de um campo numérico do navegador', () => {
    const p = { ...perfilVazio(), estab_min: 3 as unknown as string, idade_max: null as unknown as string };
    expect(perfilParaFiltros(p)).toMatchObject({ estabelecimentos_min: 3, idade_max_anos: null });
  });

  it('a faixa de capital preenche o mínimo e o máximo', () => {
    const faixas = [{ nome: 'Pequeno', ate: 100000 }, { nome: 'Médio', ate: 1000000 }, { nome: 'Grande', ate: null }];
    expect(aplicarFaixaDeCapital(perfilVazio(), faixas, 1)).toMatchObject({ capital_min: '100000', capital_max: '1000000' });
    expect(aplicarFaixaDeCapital(perfilVazio(), faixas, 2)).toMatchObject({ capital_min: '1000000', capital_max: '' });
  });
});
