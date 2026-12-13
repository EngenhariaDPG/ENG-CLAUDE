// Os testes das contas da ficha do lugar da obra (fase 22). Ponto de exemplo: o centro de uma cidade.
import { describe, expect, it } from 'vitest';
import type { CamadaSatelite } from '../../gerado/api';
import { detalheDaFoto, linksExternos, miniatura, pedacoDoPonto, resolucao, textoDaData, tipoPredio } from './lugar';

const camada = (fornecedor: string, data_texto: string | null = null): CamadaSatelite => ({
  fornecedor,
  url: 'https://exemplo/{z}/{x}/{y}',
  atribuicao: '',
  zoom_maximo: 19,
  data_texto,
});

describe('[F22-R01] os links para fora', () => {
  it('abre o ponto no Google Maps, no Street View e no Google Earth', () => {
    const l = linksExternos(-21.7613, -43.35);
    expect(l.map((x) => x.nome)).toEqual(['Google Maps', 'Street View', 'Google Earth']);
    expect(l.every((x) => x.url.startsWith('https://') && x.url.includes('-21.7613,-43.35'))).toBe(true);
  });
});

describe('[F22-R02] a data da foto', () => {
  const foto = { data: '2025-05-21', resolucao_m: 0.34, origem: 'Vantor', produto: 'Vivid Advanced' };

  it('mostra a data, a resolução e de quem é', () => {
    expect(detalheDaFoto(foto)).toBe('Foto de 21/05/2025 · 34 cm por pixel · Vantor, Vivid Advanced');
    expect(resolucao(2.4)).toBe('2,4 m por pixel');
  });

  it('cada fornecedor do seu jeito', () => {
    expect(textoDaData(camada('esri'), foto, null)).toContain('21/05/2025');
    expect(textoDaData(camada('esri'), null, null)).toContain('Atualizar dados');
    expect(textoDaData(camada('google', 'Foto de 2024 (o Google só informa o ano)'), foto, null)).toContain('2024');
    expect(textoDaData(camada('mapbox'), foto, null)).toBe('O fornecedor não informa a data da foto');
  });

  it('[F22-R04] a foto antiga tem a data dela', () => {
    expect(textoDaData(camada('mapbox'), foto, { data: '2017-07-30', resolucao_m: 0.5 })).toBe(
      'Foto antiga · Foto de 30/07/2017 · 50 cm por pixel · Esri Wayback',
    );
  });
});

describe('[F22-R04] a miniatura da foto antiga', () => {
  it('acha o pedaço do mapa que tem o ponto', () => {
    // conta conferida com o pedido de verdade ao Esri (zoom 17)
    expect(pedacoDoPonto(-21.7613, -43.35, 17)).toEqual({ x: 49752, y: 73656 });
    expect(miniatura(6036, -21.7613, -43.35)).toContain('/tile/6036/17/73656/49752');
  });
});

describe('[F23-R08] o tipo do prédio', () => {
  it('em português, e o sem tipo', () => {
    expect(tipoPredio('industrial')).toBe('industrial');
    expect(tipoPredio('apartments')).toBe('residencial');
    expect(tipoPredio('yes')).toBe('sem tipo no mapa');
  });
});
