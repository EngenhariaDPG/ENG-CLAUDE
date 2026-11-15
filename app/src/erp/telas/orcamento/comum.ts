// O que as telas do orçamento dividem: rótulos de status, canais de aceite e motivos de recusa, e
// os itens novos em branco.

import type { CanalAceite, ItemOrcamento, MotivoRecusa, StatusOrcamento } from '../../gerado/api';
import type { Tom } from '$lib/formato';

/** Rótulo e cor de cada status. */
export const STATUS: Record<StatusOrcamento, [string, Tom]> = {
  rascunho: ['rascunho', 'cinza'],
  enviado: ['enviado', 'azul'],
  aceito: ['aceito', 'verde'],
  recusado: ['recusado', 'vermelho'],
  substituido: ['substituído', 'cinza'],
};

/** Por onde o cliente aceitou. */
export const CANAIS: Record<CanalAceite, string> = {
  assinatura: 'Assinou a proposta',
  whatsapp: 'WhatsApp',
  email: 'E-mail',
  verbal: 'De boca (reunião ou telefone)',
  pedido_compra: 'Pedido de compra',
  outro: 'Outro',
};

/** Por que o cliente recusou. */
export const MOTIVOS: Record<MotivoRecusa, string> = {
  preco: 'Achou caro',
  prazo: 'O prazo não serviu',
  concorrente: 'Fechou com outro',
  desistiu: 'Desistiu do serviço',
  sem_resposta: 'Não respondeu',
  outro: 'Outro motivo',
};

/** Um item avulso em branco (sem catálogo). */
export function itemAvulso(): ItemOrcamento {
  return {
    servico_id: null, descricao: '', detalhe: null, quantidade: '1', unidade: 'un', composicao: [], preco_unitario: null,
    exige_art: false, documentos: [], recorrente: false, periodicidade_meses: null,
  };
}
