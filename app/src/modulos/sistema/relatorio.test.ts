import { describe, expect, it } from 'vitest';
import type { SecaoRelatorio } from '$lib/tipos';
import { filtrarSecoes, nomeDoEstado, pastaDoArquivo } from './relatorio';

const secoes: SecaoRelatorio[] = [
  {
    titulo: 'Bases locais',
    explicacao: '',
    itens: [
      { nome: 'Base da Receita — MG', estado: 'ok', valor: '10 estabelecimentos', detalhe: '' },
      { nome: 'Dívida ativa (PGFN)', estado: 'atencao', valor: 'nunca importada', detalhe: '' },
    ],
  },
  { titulo: 'Uso', explicacao: '', itens: [{ nome: 'BNDES', estado: 'falha', valor: '0 ok', detalhe: 'respondeu 503' }] },
];

describe('[F26-R01] relatório de funcionamento na tela', () => {
  it('as abas separam falhas e atenções', () => {
    expect(filtrarSecoes(secoes, 'tudo', '').flatMap((s) => s.itens)).toHaveLength(3);
    expect(filtrarSecoes(secoes, 'problemas', '').flatMap((s) => s.itens).map((i) => i.nome)).toEqual(['Dívida ativa (PGFN)', 'BNDES']);
    expect(filtrarSecoes(secoes, 'falhas', '').map((s) => s.titulo)).toEqual(['Uso']);
  });
  it('a busca olha o nome, o valor e o detalhe', () => {
    expect(filtrarSecoes(secoes, 'tudo', '503').flatMap((s) => s.itens).map((i) => i.nome)).toEqual(['BNDES']);
    expect(filtrarSecoes(secoes, 'tudo', 'nada disso')).toEqual([]);
  });
  it('nomes e pasta', () => {
    expect(nomeDoEstado('atencao')).toBe('Atenção');
    expect(pastaDoArquivo('C:\\Eng\\diagnostico\\relatorio.md')).toBe('C:\\Eng\\diagnostico');
    expect(pastaDoArquivo('/home/x/diagnostico/relatorio.md')).toBe('/home/x/diagnostico');
  });
});
