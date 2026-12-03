// O que as telas dos equipamentos em obra dividem (fase 8 do acabamento, docs/acabamento/fase-8.md):
// a situação do prazo da inspeção nas cinco cores (F8-R03), a periodicidade escrita ("a cada 2
// semanas"), as respostas do checklist e os rótulos dos tipos de campo próprio.

import type { Cor } from '$lib/situacao';
import type { ConclusaoLaudo, Periodicidade, Resposta, Situacao as SituacaoInspecao, TipoCampo, Unidade } from '../../gerado/api';

/** A situação do prazo: rótulo e cor (F8-R03: vermelho atrasada, amarelo na semana, azul depois, verde feita). */
export const SITUACAO: Record<SituacaoInspecao, [string, Cor]> = {
  atrasada: ['Atrasada', 'vermelho'],
  proxima: ['Vence logo', 'amarelo'],
  depois: ['Em dia', 'azul'],
  feita: ['Feita', 'verde'],
};

/** As unidades da periodicidade, para o seletor. */
export const UNIDADES: [Unidade, string][] = [
  ['dias', 'dias'],
  ['semanas', 'semanas'],
  ['meses', 'meses'],
];

/** "a cada 1 mês", "a cada 2 semanas" (o mesmo texto do servidor, `Periodicidade::texto`). */
export function periodicidade(p: Periodicidade | null | undefined): string {
  if (!p) return '';
  const um = p.numero === 1;
  const nome = { dias: um ? 'dia' : 'dias', semanas: um ? 'semana' : 'semanas', meses: um ? 'mês' : 'meses' }[p.unidade];
  return `a cada ${p.numero} ${nome}`;
}

/** As respostas do checklist: rótulo e cor. */
export const RESPOSTA: Record<Resposta, [string, Cor]> = {
  conforme: ['Conforme', 'verde'],
  nao_conforme: ['Não conforme', 'vermelho'],
  nao_se_aplica: ['Não se aplica', 'cinza'],
  // F11-R01: a lista e o texto só informam
  informado: ['Informado', 'cinza'],
};

/** Os tipos de campo próprio (F8-R09). */
export const TIPOS_DE_CAMPO: [TipoCampo, string][] = [
  ['texto', 'Texto'],
  ['numero', 'Número'],
  ['data', 'Data'],
  ['escolha', 'Escolha'],
];

/** O número do CNO como a Receita mostra: 00.000.00000/00 (fase 9, F9-R01). */
export function cnoFormatado(n: string | null | undefined): string {
  if (!n || !/^\d{12}$/.test(n)) return n ?? '';
  return `${n.slice(0, 2)}.${n.slice(2, 5)}.${n.slice(5, 10)}/${n.slice(10)}`;
}

/** A situação no CNO para a etiqueta (fase 9, F9-R02); "nao_encontrado" é o número que não está no CNO. */
export const SITUACAO_CNO: Record<string, [string, Cor]> = {
  ativa: ['Ativa no CNO', 'verde'],
  suspensa: ['Suspensa no CNO', 'amarelo'],
  paralisada: ['Paralisada no CNO', 'vermelho'],
  encerrada: ['Encerrada no CNO', 'cinza'],
  nula: ['Nula no CNO', 'cinza'],
  outra: ['Outra situação no CNO', 'cinza'],
  nao_encontrado: ['Não encontrado no CNO', 'vermelho'],
};

/** A chave de `SITUACAO_CNO` pelo que a conferência achou. */
export function chaveCno(n: { achado?: boolean | null; situacao?: string | null } | null | undefined): string | null {
  if (!n || n.achado == null) return null;
  return n.achado ? (n.situacao ?? 'outra') : 'nao_encontrado';
}

/** A conclusão do laudo (fase 12): rótulo e cor da etiqueta. */
export const CONCLUSAO: Record<ConclusaoLaudo, [string, Cor]> = {
  apto: ['Apto', 'verde'],
  apto_com_restricao: ['Apto com restrição', 'amarelo'],
  inapto: ['Inapto', 'vermelho'],
};
