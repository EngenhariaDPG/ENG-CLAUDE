// As inspeções do Eng Campo (fase 15, F15-R05): as do celular e as últimas do ERP numa lista só, com a correção que
// ainda espera por cima. Sem banco e sem tela: só regras (os testes ficam em `inspecoes.test.ts`).
//
// De onde vem cada uma:
//   - a fila: a inspeção feita aqui e ainda não enviada (muda à vontade: a correção troca a da fila);
//   - a mudança `inspecao`: a do equipamento novo, já enviada, esperando a importação no ERP;
//   - a cópia do ERP (`dados.inspecoes`): as três últimas de cada equipamento.
// A mudança `inspecao_corrigida` (a correção já feita aqui) põe a versão nova por cima da de qualquer origem.

import type { DadosCampo, InspecaoNoCampo, NovaInspecao } from '../erp/gerado/api';
import type { MudancaNaFila } from './visao';

/** Uma inspeção da fila do celular (o mesmo formato de `NaFila` do núcleo). */
export interface InspecaoDaFila {
  nova: NovaInspecao;
  feita_em: string;
  erro?: string | null;
}

/** Onde a inspeção está agora. */
export type SituacaoInspecao = 'a-enviar' | 'esperando' | 'no-erp' | 'correcao-a-enviar' | 'correcao-esperando';

/** O texto de cada situação na lista. */
export const ROTULO_SITUACAO: Record<SituacaoInspecao, string> = {
  'a-enviar': 'a enviar',
  esperando: 'no ERP, esperando a importação',
  'no-erp': 'no ERP',
  'correcao-a-enviar': 'correção a enviar',
  'correcao-esperando': 'correção no ERP, esperando a importação',
};

/** Uma inspeção na lista do celular. */
export interface InspecaoNaLista {
  uuid: string;
  equipamento_id: number;
  data: string;
  /** o número do ERP (INS-…); vazio enquanto não entrou lá */
  codigo: string | null;
  /** a versão que vale agora (a corrigida, se houver) */
  nova: NovaInspecao;
  /** de onde veio: a fila do celular ou o ERP (a mudança `inspecao` conta como ERP: já foi enviada) */
  origem: 'fila' | 'erp';
  situacao: SituacaoInspecao;
}

/** A inspeção do ERP no formato da tela da inspeção (as respostas às pendências de antes não voltam). */
export function novaDoErp(i: InspecaoNoCampo): NovaInspecao {
  return {
    uuid: i.uuid, equipamento_id: i.resumo.equipamento_id, data: i.resumo.data, itens: i.itens, pendencias: [],
    observacoes: i.observacoes ?? null, assinaturas: i.assinaturas, modelo_id: i.modelo_id ?? null, fora_do_checklist: [],
  };
}

/** Quantas perguntas não conformes. */
export const naoConformes = (n: NovaInspecao) => n.itens.filter((i) => i.resposta === 'nao_conforme').length;

/** A lista das inspeções, da mais nova para a mais antiga. */
export function listarInspecoes(d: DadosCampo | null, fila: InspecaoDaFila[], mudancas: MudancaNaFila[]): InspecaoNaLista[] {
  const porUuid = new Map<string, InspecaoNaLista>();
  for (const i of d?.inspecoes ?? []) {
    porUuid.set(i.uuid, { uuid: i.uuid, equipamento_id: i.resumo.equipamento_id, data: i.resumo.data, codigo: i.resumo.codigo,
      nova: novaDoErp(i), origem: 'erp', situacao: 'no-erp' });
  }
  for (const { mudanca: m } of mudancas) {
    if (m.tipo !== 'inspecao' || porUuid.has(m.dados.inspecao.uuid)) continue;
    const n = m.dados.inspecao;
    porUuid.set(n.uuid, { uuid: n.uuid, equipamento_id: m.dados.equipamento, data: n.data, codigo: null, nova: n, origem: 'erp', situacao: 'esperando' });
  }
  for (const f of fila) {
    porUuid.set(f.nova.uuid, { uuid: f.nova.uuid, equipamento_id: f.nova.equipamento_id, data: f.nova.data, codigo: null,
      nova: f.nova, origem: 'fila', situacao: 'a-enviar' });
  }
  // a correção mais nova de cada inspeção vale por cima (as mudanças estão na ordem em que o Denys fez)
  for (const m of mudancas) {
    if (m.mudanca.tipo !== 'inspecao_corrigida') continue;
    const i = porUuid.get(m.mudanca.dados.inspecao.uuid);
    if (!i) continue;
    i.nova = m.mudanca.dados.inspecao;
    i.situacao = m.enviada ? 'correcao-esperando' : 'correcao-a-enviar';
  }
  return [...porUuid.values()].sort((a, b) => b.data.localeCompare(a.data) || a.uuid.localeCompare(b.uuid));
}

/** A correção que ainda não foi enviada desta inspeção (a próxima correção troca esta, em vez de criar outra). */
export function correcaoNaFila(uuid: string, mudancas: MudancaNaFila[]): MudancaNaFila | undefined {
  return mudancas.find((m) => !m.enviada && m.mudanca.tipo === 'inspecao_corrigida' && m.mudanca.dados.inspecao.uuid === uuid);
}

/**
 * O aviso da inspeção nova (fase 16, F16-R04): a última inspeção do equipamento ainda espera a importação no ERP, e
 * as pendências dela só aparecem depois. Sem isso, nada.
 */
export function avisoDaUltima(equipamentoId: number, mudancas: MudancaNaFila[]): string | null {
  const esperando = mudancas.some((m) => m.enviada && m.mudanca.tipo === 'inspecao' && m.mudanca.dados.equipamento === equipamentoId);
  return esperando
    ? 'A última inspeção deste equipamento ainda espera a importação no Eng ERP. As pendências dela aparecem aqui depois de importada e sincronizada.'
    : null;
}
