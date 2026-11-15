// O que as telas do Financeiro dividem: rótulos e cores de status, formas de pagamento e os grupos
// do plano de contas; e o saldo de um título.

import type { Tom } from '$lib/formato';
import type { Titulo } from './gerado/api';

/** Rótulo e cor de cada status do título. */
export const STATUS: Record<string, [string, Tom]> = {
  aberto: ['aberto', 'azul'],
  parcial: ['parcial', 'roxo'],
  pago: ['pago', 'verde'],
  cancelado: ['cancelado', 'cinza'],
};

/** As formas de pagamento. */
export const FORMAS: [string, string][] = [
  ['pix', 'PIX'],
  ['boleto', 'Boleto'],
  ['transferencia', 'Transferência'],
  ['dinheiro', 'Dinheiro'],
  ['cartao', 'Cartão'],
  ['cheque', 'Cheque'],
  ['outro', 'Outro'],
];

/** As linhas do DRE (grupos do plano de contas). */
export const GRUPOS: Record<string, string> = {
  receita_servicos: 'Receita de serviços',
  outras_receitas: 'Outras receitas',
  impostos: 'Impostos sobre a nota',
  custo_servicos: 'Custo dos serviços',
  despesas_operacionais: 'Despesas operacionais',
  despesas_financeiras: 'Despesas financeiras',
  investimentos: 'Investimentos',
  retiradas: 'Retiradas',
};

/** O que falta de um título (valor − retenções − o que já foi quitado; nunca negativo). */
export function saldo(t: Pick<Titulo, 'valor' | 'retencoes' | 'quitado' | 'status'>): number {
  if (t.status === 'cancelado') return 0;
  return Math.max(0, Math.round((Number(t.valor) - Number(t.retencoes) - Number(t.quitado)) * 100) / 100);
}
