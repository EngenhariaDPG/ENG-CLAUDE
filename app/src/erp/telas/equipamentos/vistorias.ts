// A aba Vistorias (fase 31, F31-R01): os períodos rápidos, os agrupamentos e a busca na lista. Sem tela: o teste
// (`vistorias.test.ts`) confere as datas sem abrir o navegador.

import type { Agrupar, GrupoVistorias } from '../../gerado/api';

/** Os agrupamentos, na ordem das abas. */
export const AGRUPAMENTOS: { id: Agrupar; rotulo: string }[] = [
  { id: 'cliente', rotulo: 'Por cliente' },
  { id: 'obra', rotulo: 'Por obra' },
  { id: 'equipamento', rotulo: 'Por equipamento' },
  { id: 'mes', rotulo: 'Por mês' },
];

/** Os períodos rápidos. */
export const PERIODOS = [
  ['mes', 'Este mês'],
  ['mes_passado', 'Mês passado'],
  ['tres_meses', 'Últimos 3 meses'],
  ['ano', 'Este ano'],
] as const;

/** O nome de um período rápido. */
export type PeriodoRapido = (typeof PERIODOS)[number][0];

/** AAAA-MM-DD de ano, mês (1 a 12) e dia; o dia 0 é o último dia do mês anterior (como no `Date`). */
function iso(ano: number, mes: number, dia: number): string {
  const d = new Date(ano, mes - 1, dia);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

/** O começo e o fim do período rápido, contados a partir de `hoje` (AAAA-MM-DD). "Últimos 3 meses" = este e os dois antes. */
export function periodo(p: PeriodoRapido, hoje: string): { de: string; ate: string } {
  const [ano, mes] = [Number(hoje.slice(0, 4)), Number(hoje.slice(5, 7))];
  switch (p) {
    case 'mes':
      return { de: iso(ano, mes, 1), ate: iso(ano, mes + 1, 0) };
    case 'mes_passado':
      return { de: iso(ano, mes - 1, 1), ate: iso(ano, mes, 0) };
    case 'tres_meses':
      return { de: iso(ano, mes - 2, 1), ate: iso(ano, mes + 1, 0) };
    case 'ano':
      return { de: iso(ano, 1, 1), ate: iso(ano, 12, 31) };
  }
}

/** O texto sem acento e em minúsculas (a busca acha "agape" em "Ágape"). */
function normal(t: string): string {
  return t.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase();
}

/** Os grupos só com as vistorias que têm o texto (código, equipamento, tipo, obra, cliente ou RT); grupo vazio sai. */
export function buscar(grupos: GrupoVistorias[], texto: string): GrupoVistorias[] {
  const t = normal(texto.trim());
  if (!t) return grupos;
  return grupos
    .map((g) => ({
      ...g,
      vistorias: g.vistorias.filter((v) => normal([v.codigo, v.equipamento, v.tipo, v.obra, v.cliente, v.rt_nome ?? ''].join(' ')).includes(t)),
    }))
    .filter((g) => g.vistorias.length);
}
