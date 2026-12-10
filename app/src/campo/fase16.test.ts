// O Eng Campo com histórico, laudo e modelos (fase 16): as regras sem tela. Dados fictícios.
import { describe, expect, it } from 'vitest';
import type { DadosCampo, ItemDoHistorico } from '../erp/gerado/api';
import { historicoDo, nomeDoItem } from './historico';
import { comIds, comLocais, modeloDoZero, modelosDaLista, tipoDoModelo } from './modelos';
import { comProntos, PRONTOS } from './prontos';
import { laudoInicial, mudancaDoLaudo, NUMERO_PROVISORIO, sugerirLaudo } from './laudo';
import type { MudancaNaFila } from './visao';

function item(equipamento_id: number, tipo: string, codigo: string, data: string): ItemDoHistorico {
  return { equipamento_id, tipo, codigo, data, situacao: 'Apto', revisao_id: 40, inspecao_uuid: `u-${codigo}` };
}

function dados(): DadosCampo {
  return {
    gerado_em: '2026-12-10T08:00:00', empresa: 'Engenharia Exemplo', rt_nome: null, rt_crea: null, logo: null, ajustes: {} as DadosCampo['ajustes'],
    equipamentos: [], clientes: [], tipos: [], obras: [], arquivos: [],
    // o equipamento novo do celular (-3) foi aceito como o 12
    mudancas: [{ uuid: 'm-1', situacao: 'aceita', local_id: -3, resultado_id: 12 }],
    historico: [
      item(12, 'inspecao', 'INS-2026-0001', '2026-10-01'),
      item(12, 'laudo', 'LAU-2026-0001', '2026-12-02'),
      item(12, 'inspecao', 'INS-2026-0002', '2026-12-02'),
      item(13, 'inspecao', 'INS-2026-0003', '2026-12-05'),
    ],
  };
}

describe('fase 16', () => {
  it('[F16-R01] o histórico do equipamento: só o dele, do mais novo ao mais velho, também pelo id provisório', () => {
    const h = historicoDo(dados(), -3);
    expect(h.map((x) => x.codigo)).toEqual(['LAU-2026-0001', 'INS-2026-0002', 'INS-2026-0001']);
    expect(historicoDo(dados(), 12)).toHaveLength(3);
    expect(historicoDo(null, 12)).toEqual([]);
    expect(nomeDoItem(h[0])).toBe('Laudo técnico LAU-2026-0001');
    expect(nomeDoItem(h[1])).toBe('Inspeção INS-2026-0002');
  });

  it('[F16-R02] a sugestão do laudo é a do ERP: sem pendência, apto; com pendência, apto com restrição', () => {
    expect(sugerirLaudo([]).conclusao).toBe('apto');
    const s = sugerirLaudo(['Freio sem teste', ' Placa ilegível ']);
    expect(s.conclusao).toBe('apto_com_restricao');
    expect(s.recomendacoes).toEqual(['Corrigir: Freio sem teste', 'Corrigir: Placa ilegível']);
  });

  it('[F16-R02] o laudo começa pelo do celular, depois pelo do ERP (com o número), depois pela sugestão', () => {
    const d = dados();
    expect(laudoInicial(d, [], 'u-1', ['Freio'])).toEqual({ dados: sugerirLaudo(['Freio']), numero: NUMERO_PROVISORIO });
    d.laudos = [{ inspecao_uuid: 'u-1', laudo: { id: 1, codigo: 'LAU-2026-0001', inspecao_id: 9, equipamento_id: 12, documento_id: 4,
      emitido_em: '2026-12-02', emissoes: 1, dados: { conclusao: 'apto', parecer: 'Do ERP', recomendacoes: [] } } }];
    expect(laudoInicial(d, [], 'u-1', ['Freio'])).toMatchObject({ numero: 'LAU-2026-0001', dados: { parecer: 'Do ERP' } });
    const fila: MudancaNaFila[] = [{ uuid: 'm-9', feita_em: '2026-12-10T10:00:00', enviada: false,
      mudanca: mudancaDoLaudo(-3, 'u-1', { conclusao: 'inapto', parecer: ' Parar ', recomendacoes: ['Trocar o cabo', ' '] }) }];
    const l = laudoInicial(d, fila, 'u-1', []);
    expect(l.numero).toBe('LAU-2026-0001');
    expect(l.dados).toEqual({ conclusao: 'inapto', parecer: 'Parar', recomendacoes: ['Trocar o cabo'] });
  });

  it('[F16-R03] as perguntas ganham id no celular (o ERP mantém): o vazio e o repetido viram c1, c2…', () => {
    const p = (id: string, texto: string) => ({ id, texto, formato: 'conformidade' as const, secao: null, opcoes: [] });
    expect(comIds([p('', 'Piso'), p('c1', 'Guarda-corpo'), p('c1', 'Freio'), p('x', 'Cabo')]).map((i) => i.id)).toEqual(['c2', 'c1', 'c3', 'x']);
  });

  it('[F16-R03] o modelo e o tipo do celular entram na cópia até a importação; a correção muda as perguntas', () => {
    const balancim = PRONTOS.find((p) => p.chave === 'balancim')!;
    const novo = modeloDoZero(balancim.dados);
    expect(novo.nome.endsWith('(pronto)')).toBe(false);
    const d = comProntos({ ...dados(), mudancas: [] });
    const m = (uuid: string, mudanca: MudancaNaFila['mudanca']): MudancaNaFila => ({ uuid, feita_em: '2026-12-10T10:00:00', enviada: false, mudanca });
    const tipo = tipoDoModelo('Balancim da obra', -50, novo, { numero: 1, unidade: 'meses' });
    const corrigido = { ...novo, itens: [novo.itens[0]] };
    const fila = [
      m('m-1', { tipo: 'modelo_novo', dados: { local_id: -50, dados: novo, pronto: 'balancim' } }),
      m('m-2', { tipo: 'tipo_novo', dados: { local_id: -51, dados: tipo } }),
      m('m-3', { tipo: 'modelo_editado', dados: { modelo: -50, dados: corrigido } }),
    ];
    const l = comLocais(d, fila);
    expect(modelosDaLista(l).map((x) => x.id)).toEqual([-50]);
    expect(l.modelos!.find((x) => x.id === -50)!.dados.itens).toHaveLength(1);
    const t = l.tipos.find((x) => x.id === -51)!;
    expect(t.dados.modelo_id).toBe(-50);
    expect(t.dados.checklist).toHaveLength(1);
    expect(l.modelos!.find((x) => x.id === -50)!.tipos).toBe(1);
    expect(d.tipos.some((x) => x.id === -51)).toBe(false);
  });
});
