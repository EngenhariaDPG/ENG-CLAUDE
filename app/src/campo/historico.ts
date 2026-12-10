// O histórico do equipamento no Eng Campo (fase 16, F16-R01): as inspeções e os laudos que o ERP mandou na cópia.
// Sem banco e sem tela: só regras (os testes ficam em `fase16.test.ts`). O PDF de cada item desce do ERP na primeira
// vez que o Denys abre (`documentoDoHistorico`, no núcleo) e fica guardado como `doc-<revisão>`.

import type { DadosCampo, ItemDoHistorico } from '../erp/gerado/api';
import { resolvedor } from './visao';

/**
 * O histórico de um equipamento, do mais novo ao mais velho. O id pode ser o provisório do celular (o equipamento
 * novo já aceito no ERP): o resolvedor troca pelo id do ERP.
 */
export function historicoDo(d: DadosCampo | null, equipamento: number): ItemDoHistorico[] {
  const id = resolvedor(d)(equipamento);
  return (d?.historico ?? [])
    .filter((h) => h.equipamento_id === id)
    .sort((a, b) => b.data.localeCompare(a.data));
}

/** O nome do item na lista: "Inspeção INS-2026-0001" ou "Laudo técnico LAU-2026-0001". */
export const nomeDoItem = (h: ItemDoHistorico) => `${h.tipo === 'laudo' ? 'Laudo técnico' : 'Inspeção'} ${h.codigo}`;
