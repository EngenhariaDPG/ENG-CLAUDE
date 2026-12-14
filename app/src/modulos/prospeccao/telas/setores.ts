// As contas do painel dos setores da cidade (fase 24, F24-R06), fora da tela para terem teste.
import type { SetorDaCidade } from '$lib/tipos';

/** As ordens das abas do painel. */
export type OrdemSetores = 'empregados' | 'acidentes' | 'taxa' | 'crescendo';

/** Empregados mínimos para a taxa valer (com poucos, um acidente vira uma taxa enorme e engana). */
export const MINIMO_PARA_TAXA = 50;

/** Acidentes de 12 meses por mil empregados; `null` quando o setor tem poucos empregados ou nenhum acidente. */
export function taxaPorMil(s: SetorDaCidade): number | null {
  if (s.vinculos < MINIMO_PARA_TAXA || s.acidentes === 0) return null;
  return (s.acidentes * 1000) / s.vinculos;
}

/** Os setores na ordem da aba (sem mudar a lista recebida); a aba só mostra quem tem o número dela. */
export function ordenarSetores(l: SetorDaCidade[], ordem: OrdemSetores): SetorDaCidade[] {
  const chave: Record<OrdemSetores, (s: SetorDaCidade) => number | null> = {
    empregados: (s) => (s.vinculos > 0 ? s.vinculos : null),
    acidentes: (s) => (s.acidentes > 0 ? s.acidentes : null),
    taxa: taxaPorMil,
    crescendo: (s) => (s.saldo_12_meses > 0 ? s.saldo_12_meses : null),
  };
  const f = chave[ordem] ?? chave.empregados;
  return l
    .filter((s) => f(s) !== null)
    .sort((a, b) => (f(b) ?? 0) - (f(a) ?? 0) || b.vinculos - a.vinculos || a.cnae.localeCompare(b.cnae));
}
