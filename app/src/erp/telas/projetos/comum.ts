// O que as telas de projetos (1.2) dividem: os nomes e as cores das situações, os botões de mudar a
// situação e os nomes dos itens (orçamento, contrato, OS) com a rota de cada um.

import type { StatusProjeto } from '../../gerado/api';
import type { Tom } from '$lib/formato';

/** A situação: o texto e a cor. */
export const STATUS: Record<StatusProjeto, [string, Tom]> = {
  planejado: ['planejado', 'cinza'],
  em_andamento: ['em andamento', 'azul'],
  pausado: ['pausado', 'amarelo'],
  concluido: ['concluído', 'verde'],
  cancelado: ['cancelado', 'vermelho'],
};

/** O botão de ir para cada situação. */
export const ACAO: Record<StatusProjeto, string> = {
  planejado: 'Reabrir',
  em_andamento: 'Começar',
  pausado: 'Pausar',
  concluido: 'Concluir (entregue)',
  cancelado: 'Cancelar',
};

/** Os itens do projeto: o nome e a rota. */
export const ITEM: Record<string, [string, string]> = {
  orcamento: ['Orçamento', '/orcamentos'],
  contrato: ['Contrato', '/contratos'],
  os: ['OS', '/os'],
};

/** "Começar" vira "Retomar" quando o projeto estava pausado ou concluído. */
export function rotuloAcao(de: StatusProjeto, para: StatusProjeto): string {
  if (para === 'em_andamento' && de === 'pausado') return 'Retomar';
  if (para === 'em_andamento' && de === 'concluido') return 'Reabrir';
  return ACAO[para];
}
