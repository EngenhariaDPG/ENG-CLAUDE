// O Eng Campo antes de parear (fase 13): a cópia local e os modelos prontos como tipos. Dados fictícios.
import { describe, expect, it } from 'vitest';
import type { MudancaCampo } from '../erp/gerado/api';
import { comProntos, dadosLocais, idDoPronto, PRONTOS, prontoDoTipo, prontosParaEscolher } from './prontos';
import { montarVisao, type MudancaNaFila } from './visao';

const inicio = { empresa: ' Inspeções Exemplo ', rt_nome: 'Fulano de Tal', rt_crea: '' };

describe('o Eng Campo antes de parear', () => {
  it('[F13-R01] a cópia local leva a empresa e o RT para o relatório, e começa vazia', () => {
    const d = dadosLocais(inicio);
    expect(d.empresa).toBe('Inspeções Exemplo');
    expect(d.rt_nome).toBe('Fulano de Tal');
    expect(d.rt_crea).toBeNull(); // o opcional em branco fica vazio
    expect(d.ajustes.relatorio_titulo).toBe('Relatório de inspeção');
    expect(d.equipamentos).toEqual([]);
    expect(d.tipos).toEqual([]);
  });

  it('[F13-R02] os modelos prontos viram tipos com as perguntas e o modelo de mesmo id', () => {
    const d = comProntos(dadosLocais(inicio));
    expect(PRONTOS).toHaveLength(9);
    expect(d.tipos).toHaveLength(9);
    const elevador = PRONTOS.findIndex((p) => p.chave === 'elevador_cremalheira');
    const tipo = d.tipos.find((t) => t.id === idDoPronto(elevador))!;
    expect(tipo.dados.nome).not.toMatch(/\(pronto\)/);
    expect(tipo.dados.checklist.length).toBeGreaterThan(5);
    expect(tipo.dados.modelo_id).toBe(tipo.id);
    const modelo = d.modelos!.find((m) => m.id === tipo.id)!;
    expect(modelo.pronto).toBe('elevador_cremalheira');
    expect(modelo.dados.relatorio.blocos.length).toBeGreaterThan(0);
    expect(prontoDoTipo(tipo.id)?.chave).toBe('elevador_cremalheira');
    expect(prontoDoTipo(3)).toBeUndefined(); // o tipo do ERP não é pronto
    // pôr de novo não duplica
    expect(comProntos(d).tipos).toHaveLength(9);
  });

  it('[F13-R02] o equipamento novo de modelo pronto segue as perguntas do pronto na visão', () => {
    const d = comProntos(dadosLocais(inicio));
    const id = idDoPronto(PRONTOS.findIndex((p) => p.chave === 'balancim'));
    const mudanca: MudancaCampo = { tipo: 'equipamento_novo', dados: { local_id: -5, equipamento: { cliente: -4, tipo_id: id,
      identificacao: 'Balancim 1', fabricante: null, modelo: null, numero_serie: null, capacidade: null, observacoes: null, modelo_pronto: 'balancim' } } };
    const fila: MudancaNaFila[] = [{ uuid: 'u1', feita_em: '2026-12-07T08:00:00', mudanca, enviada: false, erro: null }];
    const e = montarVisao(d, fila).equipamentos[0];
    expect(e.tipo.modelo_id).toBe(id);
    expect(e.checklist).toEqual(PRONTOS.find((p) => p.chave === 'balancim')!.dados.itens);
  });

  it('[F13-R02] depois de parear, some o pronto que um tipo do ERP já usa (o tipo dele continua na cópia)', () => {
    const local = comProntos(dadosLocais(inicio));
    const betoneira = PRONTOS.find((p) => p.chave === 'betoneira')!;
    const doErp = { ...dadosLocais(inicio), tipos: [{ id: 7, dados: { nome: 'Betoneira', campos: [], checklist: [], periodicidade: { numero: 1, unidade: 'meses' as const }, modelo_id: 30 } }],
      modelos: [{ id: 30, dados: betoneira.dados, pronto: 'betoneira', tipos: 1, arquivado: false }] };
    expect(prontosParaEscolher(local)).toHaveLength(9);
    const d = comProntos(doErp);
    const escolher = prontosParaEscolher(d);
    expect(escolher).toHaveLength(8);
    expect(escolher.some((t) => t.dados.nome.startsWith('Betoneira'))).toBe(false);
    expect(d.tipos.filter((t) => t.id < 0)).toHaveLength(9);
    expect(d.tipos.some((t) => t.id === 7)).toBe(true);
  });

  it('[F16-R03] o modelo do ERP feito de um pronto, sem tipo que o use, não esconde o pronto', () => {
    const balancim = PRONTOS.find((p) => p.chave === 'balancim')!;
    const doErp = { ...dadosLocais(inicio), modelos: [{ id: 31, dados: balancim.dados, pronto: 'balancim', tipos: 0, arquivado: false }] };
    expect(prontosParaEscolher(comProntos(doErp))).toHaveLength(9);
  });

  it('[F20-R02] a grua entra no fim: os prontos antigos guardados no celular não mudam de id', () => {
    const chaves = PRONTOS.map((p) => p.chave);
    expect(chaves.slice(0, 8)).toEqual(['betoneira', 'mini_grua', 'guincho_de_coluna', 'elevador_cremalheira', 'balancim',
      'linha_de_vida', 'vaso_de_pressao', 'pmoc']);
    expect(chaves[8]).toBe('grua');
  });
});

