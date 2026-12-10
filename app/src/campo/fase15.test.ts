// O Eng Campo mais independente (fase 15): as regras sem tela. Dados fictícios.
import { afterEach, describe, expect, it, vi } from 'vitest';
import type { DadosCampo, EquipamentoNoCampo, InspecaoNoCampo, NovaInspecao } from '../erp/gerado/api';
import { enderecoDoPonto, linkDoMapa } from './gps';
import { correcaoNaFila, listarInspecoes, naoConformes, novaDoErp } from './inspecoes';
import { achou, cnpjComMascara, cnpjLimpo } from './texto';
import { montarVisao, type MudancaNaFila } from './visao';

function equipamento(id: number): EquipamentoNoCampo {
  return {
    resumo: { id, codigo: `EQP-${id}`, identificacao: `Elevador ${id}`, tipo_id: 1, tipo_nome: 'Elevador', parceiro_id: 5,
      parceiro_nome: 'Locadora Exemplo', numero_serie: null, obra_id: 1, obra_nome: 'Obra A', construtora: null,
      liberacao_inicial: '2026-12-01', periodicidade: { numero: 1, unidade: 'meses' }, ultima_inspecao: null, proxima: null,
      situacao: null, arquivado: false },
    dados: { parceiro_id: 5, tipo_id: 1, identificacao: `Elevador ${id}`, fabricante: null, modelo: null, numero_serie: null, capacidade: null, campos: {}, observacoes: null },
    tipo: { nome: 'Elevador', campos: [], checklist: [], periodicidade: { numero: 1, unidade: 'meses' } },
    obra: null, checklist: [], pendencias: [],
  };
}

const nova = (uuid: string, data: string, resposta: 'conforme' | 'nao_conforme'): NovaInspecao => ({
  uuid, equipamento_id: 10, data, pendencias: [], observacoes: null, itens: [{ id: 'a', texto: 'Cabo de aço', resposta, valor: null, observacao: null, fotos: [] }],
});

function doErp(uuid: string, data: string): InspecaoNoCampo {
  return {
    id: 7, uuid, itens: nova(uuid, data, 'nao_conforme').itens, observacoes: 'Do ERP', assinaturas: [], modelo_id: null,
    resumo: { id: 7, codigo: 'INS-2026-0007', equipamento_id: 10, obra_id: 1, obra_nome: 'Obra A', data, conformes: 0, nao_conformes: 1, nao_se_aplica: 0, documento_id: 3, origem: 'celular', arquivada: false },
  };
}

function dados(): DadosCampo {
  return {
    gerado_em: '2026-12-08T08:00:00', empresa: 'Engenharia Exemplo', rt_nome: null, rt_crea: null, logo: null, ajustes: {} as DadosCampo['ajustes'],
    equipamentos: [equipamento(10)], clientes: [{ id: 5, nome: 'Locadora Exemplo' }, { id: 6, nome: 'Outra Locadora' }],
    tipos: [], obras: [], arquivos: [], mudancas: [], inspecoes: [doErp('u-erp', '2026-12-01')],
  };
}

let n = 0;
const na = (mudanca: MudancaNaFila['mudanca'], enviada = false): MudancaNaFila => ({ uuid: `m${++n}`, feita_em: `2026-12-08T09:00:0${n % 10}`, mudanca, enviada });

describe('o Eng Campo mais independente (fase 15)', () => {
  it('[F15-R02] o cliente novo com o contato e a correção do cliente do ERP entram na visão', () => {
    const fila = [
      na({ tipo: 'cliente_novo', dados: { local_id: -1, nome: 'Locadora Nova', contato: { cnpj: '11222333000181', cidade: 'Juiz de Fora', uf: 'MG' } } }),
      na({ tipo: 'cliente_editado', dados: { cliente: 5, nome: 'Locadora Corrigida', contato: { telefone: '(32) 3333-0000' } } }),
    ];
    const v = montarVisao(dados(), fila);
    expect(v.clientes.find((c) => c.id === -1)).toMatchObject({ nome: 'Locadora Nova', cnpj: '11222333000181', cidade: 'Juiz de Fora' });
    expect(v.clientes.find((c) => c.id === 5)).toMatchObject({ nome: 'Locadora Corrigida', telefone: '(32) 3333-0000' });
    expect(v.equipamentos[0].resumo.parceiro_nome).toBe('Locadora Corrigida');
    expect([...v.clientesPendentes].sort()).toEqual([-1, 5]);
  });

  it('[F15-R02] a busca sem acento e o CNPJ com e sem a máscara', () => {
    expect(achou('inspecoes jf', 'Inspeções', 'JF Locações')).toBe(true);
    expect(achou('grua', 'Elevador 3')).toBe(false);
    expect(achou('', 'qualquer')).toBe(true);
    expect(cnpjLimpo('11.222.333/0001-81')).toBe('11222333000181');
    expect(cnpjLimpo('123')).toBeNull();
    expect(cnpjComMascara('11222333000181')).toBe('11.222.333/0001-81');
  });

  it('[F15-R03] o endereço do ponto pela internet e o link do mapa; sem internet, nada', async () => {
    const resposta = { address: { road: 'Rua Exemplo', house_number: '100', suburb: 'Centro', city: 'Juiz de Fora', 'ISO3166-2-lvl4': 'BR-MG' } };
    vi.stubGlobal('fetch', vi.fn(async () => new Response(JSON.stringify(resposta))));
    expect(await enderecoDoPonto({ latitude: -21.76, longitude: -43.35 })).toEqual({ endereco: 'Rua Exemplo, 100 – Centro', cidade: 'Juiz de Fora', uf: 'MG' });
    vi.stubGlobal('fetch', vi.fn(async () => { throw new TypeError('sem rede'); }));
    expect(await enderecoDoPonto({ latitude: -21.76, longitude: -43.35 })).toBeNull();
    expect(linkDoMapa({ latitude: -21.76, longitude: -43.35 })).toContain('query=-21.76,-43.35');
  });

  it('[F15-R04] a correção do equipamento troca o dono na visão', () => {
    const fila = [na({ tipo: 'equipamento_editado', dados: { equipamento: 10, dados: { identificacao: 'Elevador 10-A', fabricante: null, modelo: null, numero_serie: null, capacidade: null, observacoes: null, cliente: 6 } } })];
    const e = montarVisao(dados(), fila).equipamentos[0];
    expect(e.resumo).toMatchObject({ identificacao: 'Elevador 10-A', parceiro_id: 6, parceiro_nome: 'Outra Locadora' });
    expect(e.dados.parceiro_id).toBe(6);
  });

  it('[F15-R05] a lista junta a fila, a mudança que espera e o ERP, com a correção por cima', () => {
    const fila = [{ nova: nova('u-fila', '2026-12-08', 'conforme'), feita_em: '2026-12-08T10:00:00' }];
    const mudancas = [
      na({ tipo: 'inspecao', dados: { equipamento: -3, inspecao: { ...nova('u-mud', '2026-12-05', 'conforme'), equipamento_id: -3 } } }, true),
      na({ tipo: 'inspecao_corrigida', dados: { equipamento: 10, inspecao: { ...nova('u-erp', '2026-12-01', 'conforme'), observacoes: 'Corrigida' } } }),
    ];
    const l = listarInspecoes(dados(), fila, mudancas);
    expect(l.map((i) => [i.uuid, i.situacao, i.origem])).toEqual([
      ['u-fila', 'a-enviar', 'fila'], ['u-mud', 'esperando', 'erp'], ['u-erp', 'correcao-a-enviar', 'erp'],
    ]);
    expect(l[2].codigo).toBe('INS-2026-0007');
    expect(l[2].nova.observacoes).toBe('Corrigida');
    expect(naoConformes(l[2].nova)).toBe(0);
    // a próxima correção troca a que ainda não foi; depois de enviada, vale uma nova
    expect(correcaoNaFila('u-erp', mudancas)?.uuid).toBe(mudancas[1].uuid);
    expect(correcaoNaFila('u-erp', [{ ...mudancas[1], enviada: true }])).toBeUndefined();
  });

  it('[F15-R05] a inspeção do ERP vira a da tela sem as respostas às pendências de antes', () => {
    const n2 = novaDoErp(doErp('u-erp', '2026-12-01'));
    expect(n2).toMatchObject({ uuid: 'u-erp', equipamento_id: 10, data: '2026-12-01', pendencias: [], observacoes: 'Do ERP', fora_do_checklist: [] });
  });
});

afterEach(() => vi.unstubAllGlobals());

describe('as pendências da última visita (fase 16)', () => {
  it('[F16-R04] avisa quando a última inspeção do equipamento ainda espera a importação', async () => {
    const { avisoDaUltima } = await import('./inspecoes');
    const enviada = na({ tipo: 'inspecao', dados: { equipamento: -3, inspecao: { ...nova('u-x', '2026-11-08', 'nao_conforme'), equipamento_id: -3 } } }, true);
    expect(avisoDaUltima(-3, [enviada])).toMatch(/espera a importação/);
    expect(avisoDaUltima(10, [enviada])).toBeNull();
    expect(avisoDaUltima(-3, [{ ...enviada, enviada: false }])).toBeNull();
  });
});
