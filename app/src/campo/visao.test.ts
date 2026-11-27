// A visão do Eng Campo (fase 8): a cópia do ERP com as mudanças do celular por cima. Dados fictícios.
import { describe, expect, it } from 'vitest';
import type { DadosCampo, EquipamentoNoCampo } from '../erp/gerado/api';
import { idProvisorio, inspecaoEspera, montarVisao, resolvedor, resolvidas, type MudancaNaFila } from './visao';

const obra = (nome: string) => ({ nome, endereco: null, cidade: null, uf: null, construtora: `Construtora de ${nome}`, contato_nome: null, contato_telefone: null, observacoes: null });

function equipamentoDoErp(id: number, obraId: number | null): EquipamentoNoCampo {
  return {
    resumo: { id, codigo: `EQP-${id}`, identificacao: `Elevador ${id}`, tipo_id: 1, tipo_nome: 'Elevador cremalheira', parceiro_id: 5,
      parceiro_nome: 'Locadora Exemplo', numero_serie: null, obra_id: obraId, obra_nome: obraId ? 'Obra A' : null, construtora: null,
      liberacao_inicial: obraId ? '2026-10-01' : null, periodicidade: { numero: 1, unidade: 'meses' }, ultima_inspecao: null,
      proxima: obraId ? '2026-12-01' : null, situacao: obraId ? 'depois' : null, arquivado: false },
    dados: { parceiro_id: 5, tipo_id: 1, identificacao: `Elevador ${id}`, fabricante: null, modelo: null, numero_serie: null, capacidade: null, campos: {}, observacoes: null },
    tipo: { nome: 'Elevador cremalheira', campos: [], checklist: [{ id: 'cabo', texto: 'Cabo de aço' }], periodicidade: { numero: 1, unidade: 'meses' } },
    obra: obraId ? obra('Obra A') : null,
    checklist: [{ id: 'cabo', texto: 'Cabo de aço' }],
    pendencias: [],
  };
}

function dados(mudancas: DadosCampo['mudancas'] = []): DadosCampo {
  return {
    gerado_em: '2026-11-27T08:00:00', empresa: 'Engenharia Exemplo', rt_nome: null, rt_crea: null, logo: null,
    ajustes: {} as DadosCampo['ajustes'],
    equipamentos: [equipamentoDoErp(10, 1), equipamentoDoErp(11, null)],
    clientes: [{ id: 5, nome: 'Locadora Exemplo' }],
    tipos: [{ id: 1, dados: { nome: 'Elevador cremalheira', campos: [], checklist: [{ id: 'cabo', texto: 'Cabo de aço' }], periodicidade: { numero: 1, unidade: 'meses' } } }],
    obras: [{ id: 1, dados: obra('Obra A') }],
    arquivos: [],
    mudancas,
  };
}

let n = 0;
const na = (mudanca: MudancaNaFila['mudanca'], enviada = false): MudancaNaFila => ({ uuid: `u${++n}`, feita_em: `2026-11-27T08:00:0${n % 10}`, mudanca, enviada });

describe('[F8-R11] obra e equipamento novos no celular', () => {
  it('o cliente, a obra e o equipamento novos entram na visão, com o checklist modelo do tipo', () => {
    const fila = [
      na({ tipo: 'cliente_novo', dados: { local_id: -1, nome: 'Locadora Nova' } }),
      na({ tipo: 'obra_nova', dados: { local_id: -2, obra: obra('Residencial Novo') } }),
      na({ tipo: 'equipamento_novo', dados: { local_id: -3, equipamento: { cliente: -1, tipo_id: 1, identificacao: 'Elevador 9', fabricante: null, modelo: null, numero_serie: 'SN-9', capacidade: null, observacoes: null } } }),
      na({ tipo: 'ida', dados: { equipamento: -3, obra: -2, liberacao_inicial: '2026-11-27' } }),
    ];
    const v = montarVisao(dados(), fila);
    const novo = v.equipamentos.find((e) => e.resumo.id === -3)!;
    expect(novo.resumo.parceiro_nome).toBe('Locadora Nova');
    expect(novo.obra?.nome).toBe('Residencial Novo');
    expect(novo.resumo.liberacao_inicial).toBe('2026-11-27');
    expect(novo.checklist.map((c) => c.id)).toEqual(['cabo']);
    expect([...v.pendentes]).toEqual([-3]);
    expect([...v.obrasPendentes]).toEqual([-2]);
    expect([...v.clientesPendentes]).toEqual([-1]);
    expect(inspecaoEspera(-3, fila, dados()), 'a inspeção do equipamento novo espera a importação').toBe(true);
  });
  it('o id provisório é negativo e inteiro', () => {
    const id = idProvisorio();
    expect(id).toBeLessThan(0);
    expect(Number.isSafeInteger(id)).toBe(true);
  });
});

describe('[F8-R12] mudanças no celular', () => {
  it('ida, saída e correções mudam a ficha antes da importação; o prazo do ERP some', () => {
    const fila = [
      na({ tipo: 'obra_nova', dados: { local_id: -20, obra: obra('Obra B') } }),
      na({ tipo: 'ida', dados: { equipamento: 10, obra: -20, liberacao_inicial: '2026-11-27' } }),
      na({ tipo: 'equipamento_editado', dados: { equipamento: 11, dados: { identificacao: 'Elevador 11-A', fabricante: 'Fabricante Exemplo', modelo: null, numero_serie: 'SN-11', capacidade: null, observacoes: null } } }),
      na({ tipo: 'obra_editada', dados: { obra: 1, dados: { ...obra('Obra A'), contato_nome: 'Mestre de obras' } } }),
    ];
    const v = montarVisao(dados(), fila);
    const e10 = v.equipamentos.find((e) => e.resumo.id === 10)!;
    expect(e10.obra?.nome).toBe('Obra B');
    expect(e10.resumo.situacao).toBeNull();
    expect(e10.resumo.proxima).toBeNull();
    expect(v.equipamentos.find((e) => e.resumo.id === 11)!.dados.fabricante).toBe('Fabricante Exemplo');
    expect(v.obras.find((o) => o.id === 1)!.dados.contato_nome).toBe('Mestre de obras');
    expect(v.obrasPendentes.has(1) && !v.pendentes.has(1), 'a obra 1 corrigida não marca o equipamento 1').toBe(true);
    expect(inspecaoEspera(10, fila, dados()), 'a inspeção depois da ida espera').toBe(true);
    expect(inspecaoEspera(11, fila, dados()), 'a correção não segura a inspeção').toBe(false);
    const saida = montarVisao(dados(), [na({ tipo: 'saida', dados: { equipamento: 10, saida: '2026-11-27' } })]);
    expect(saida.equipamentos.find((e) => e.resumo.id === 10)!.obra).toBeNull();
  });
  it('o provisório aceito no ERP vira o id do ERP; as resolvidas saem da fila', () => {
    const d = dados([{ uuid: 'u-obra', situacao: 'aceita', local_id: -30, resultado_id: 2 }, { uuid: 'u-x', situacao: 'recusada', local_id: null, resultado_id: null }]);
    d.obras.push({ id: 2, dados: obra('Obra C') });
    expect(resolvedor(d)(-30)).toBe(2);
    const ida = na({ tipo: 'ida', dados: { equipamento: 11, obra: -30, liberacao_inicial: '2026-11-27' } });
    const v = montarVisao(d, [ida]);
    expect(v.equipamentos.find((e) => e.resumo.id === 11)!.obra?.nome).toBe('Obra C');
    const fila = [{ ...na({ tipo: 'obra_nova', dados: { local_id: -30, obra: obra('Obra C') } }), uuid: 'u-obra' }, { ...ida, uuid: 'u-x' }];
    const r = resolvidas(d, fila);
    expect(r.aceitas.map((m) => m.uuid)).toEqual(['u-obra']);
    expect(r.recusadas.map((m) => m.uuid)).toEqual(['u-x']);
  });
});
