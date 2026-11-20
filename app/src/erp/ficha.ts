// O que as fichas do ERP têm em comum (fase 3 do acabamento, docs/acabamento/fase-3.md): o caminho do
// alto (F3-R01), quando os campos ficam abertos para editar (F3-R07 a F3-R09) e o link de WhatsApp do
// cabeçalho do cliente (F3-R04). Só funções puras, testadas em `ficha.test.ts`.

import { numeroWhatsapp } from '$lib/formato';
import type { StatusContrato, StatusOrcamento, StatusOs } from './gerado/api';

/** Um passo do caminho do alto. */
export interface Passo {
  rotulo: string;
  href?: string;
}

/** O projeto de uma coisa, como as fichas recebem do servidor (`projeto_de`). */
export interface ProjetoDoItem {
  id: number;
  codigo: string;
  dados: { titulo: string };
}

/**
 * O caminho de um orçamento, contrato ou OS: Clientes › cliente › projeto (quando há) › item. Substitui
 * a linha "ligar a um projeto" do alto das fichas (F3-R10).
 */
export function caminhoDoItem(cliente: { id: number; nome: string } | null, projeto: ProjetoDoItem | null, item: string): Passo[] {
  const l: Passo[] = [{ rotulo: 'Clientes', href: '#/clientes' }];
  if (cliente) l.push({ rotulo: cliente.nome, href: `#/clientes/${cliente.id}` });
  if (projeto) l.push({ rotulo: `${projeto.codigo} · ${projeto.dados.titulo}`, href: `#/projetos/${projeto.id}` });
  l.push({ rotulo: item });
  return l;
}

/** O caminho da ficha do cliente. */
export const caminhoDoCliente = (nome: string): Passo[] => [{ rotulo: 'Clientes', href: '#/clientes' }, { rotulo: nome }];

/** O orçamento só fica aberto para editar no rascunho (o enviado muda por "Nova revisão", F3-R07). */
export const orcamentoEditavel = (s: StatusOrcamento) => s === 'rascunho';

/** O contrato só fica aberto para editar no rascunho (o ativo muda por aditivo, F3-R08). */
export const contratoEditavel = (s: StatusContrato) => s === 'rascunho';

/** A OS fica aberta enquanto não termina (concluída ou cancelada abre só para ler, F3-R09). */
export const osEditavel = (s: StatusOs) => s === 'aberta' || s === 'em_execucao';

/** O link de WhatsApp de um telefone (`null` quando o número não serve). */
export function linkWhatsapp(telefone: string | null | undefined): string | null {
  const n = numeroWhatsapp(telefone);
  return n ? `https://wa.me/${n}` : null;
}
