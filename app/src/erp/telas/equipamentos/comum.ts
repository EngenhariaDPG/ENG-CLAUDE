// O que as telas dos equipamentos em obra dividem (fase 8 do acabamento, docs/acabamento/fase-8.md):
// a situação do prazo da inspeção nas cinco cores (F8-R03), a periodicidade escrita ("a cada 2
// semanas"), as respostas do checklist e os rótulos dos tipos de campo próprio.

import type { Cor } from '$lib/situacao';
import type { Periodicidade, Resposta, Situacao as SituacaoInspecao, TipoCampo, Unidade } from '../../gerado/api';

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
};

/** Os tipos de campo próprio (F8-R09). */
export const TIPOS_DE_CAMPO: [TipoCampo, string][] = [
  ['texto', 'Texto'],
  ['numero', 'Número'],
  ['data', 'Data'],
  ['escolha', 'Escolha'],
];
