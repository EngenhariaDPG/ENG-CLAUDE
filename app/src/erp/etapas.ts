// A ordem das situações de cada coisa do ERP, para a barra de etapas das fichas (F3-R02, ADR 0049).
// O caminho normal vai da primeira à última etapa; as situações finais fora dele (recusado,
// cancelado, substituído) aparecem no fim, em vermelho ou cinza.

import type { StatusContrato, StatusOrcamento, StatusOs, StatusProjeto } from './gerado/api';

/** Uma etapa da barra. */
export interface Etapa {
  id: string;
  rotulo: string;
}

/** O que a barra desenha: as etapas do caminho normal, a atual e a final fora do caminho (se for o caso). */
export interface Barra {
  etapas: Etapa[];
  atual: string;
  fora?: { rotulo: string; tom: 'vermelho' | 'cinza' };
}

const ORCAMENTO: Etapa[] = [
  { id: 'rascunho', rotulo: 'Rascunho' },
  { id: 'enviado', rotulo: 'Enviado' },
  { id: 'aceito', rotulo: 'Aceito' },
];
const CONTRATO: Etapa[] = [
  { id: 'rascunho', rotulo: 'Rascunho' },
  { id: 'ativo', rotulo: 'Ativo' },
  { id: 'encerrado', rotulo: 'Encerrado' },
];
const OS: Etapa[] = [
  { id: 'aberta', rotulo: 'Aberta' },
  { id: 'em_execucao', rotulo: 'Em execução' },
  { id: 'concluida', rotulo: 'Concluída' },
];
const PROJETO: Etapa[] = [
  { id: 'planejado', rotulo: 'Planejado' },
  { id: 'em_andamento', rotulo: 'Em andamento' },
  { id: 'concluido', rotulo: 'Concluído' },
];

/** As situações finais fora do caminho normal de cada coisa. */
const FORA: Record<string, { rotulo: string; tom: 'vermelho' | 'cinza'; ate: string }> = {
  'orcamento:recusado': { rotulo: 'Recusado', tom: 'vermelho', ate: 'enviado' },
  'orcamento:substituido': { rotulo: 'Substituído por outra revisão', tom: 'cinza', ate: 'enviado' },
  'contrato:cancelado': { rotulo: 'Cancelado', tom: 'vermelho', ate: 'ativo' },
  'os:cancelada': { rotulo: 'Cancelada', tom: 'vermelho', ate: 'aberta' },
  'projeto:cancelado': { rotulo: 'Cancelado', tom: 'vermelho', ate: 'em_andamento' },
  // pausado não é final: fica na etapa "em andamento", com o aviso de pausa
  'projeto:pausado': { rotulo: 'Pausado', tom: 'cinza', ate: 'em_andamento' },
};

function barra(tipo: string, etapas: Etapa[], status: string): Barra {
  const f = FORA[`${tipo}:${status}`];
  if (f) return { etapas, atual: f.ate, fora: { rotulo: f.rotulo, tom: f.tom } };
  return { etapas, atual: status };
}

/** A barra do orçamento. */
export const barraOrcamento = (s: StatusOrcamento) => barra('orcamento', ORCAMENTO, s);
/** A barra do contrato. */
export const barraContrato = (s: StatusContrato) => barra('contrato', CONTRATO, s);
/** A barra da OS. */
export const barraOs = (s: StatusOs) => barra('os', OS, s);
/** A barra do projeto. */
export const barraProjeto = (s: StatusProjeto) => barra('projeto', PROJETO, s);
