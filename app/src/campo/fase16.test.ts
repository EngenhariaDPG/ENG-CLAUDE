// O Eng Campo com histórico, laudo e modelos (fase 16): as regras sem tela. Dados fictícios.
import { describe, expect, it } from 'vitest';
import type { DadosCampo, ItemDoHistorico } from '../erp/gerado/api';
import { historicoDo, nomeDoItem } from './historico';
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
});
