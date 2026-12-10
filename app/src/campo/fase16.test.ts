// O Eng Campo com histórico, laudo e modelos (fase 16): as regras sem tela. Dados fictícios.
import { describe, expect, it } from 'vitest';
import type { DadosCampo, ItemDoHistorico } from '../erp/gerado/api';
import { historicoDo, nomeDoItem } from './historico';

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
});
