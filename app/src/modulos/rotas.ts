// Todas as rotas do Eng: a tabela de cada módulo junta aqui (etapa 6 da ADR 0022). Rota nova
// entra no `rotas.ts` do módulo dono; o programa dono dela está em `$lib/programas`.

import { GRUPOS_MENU, type AbaDeSecao, type AtalhoCriar, type GrupoMenu, type ItemDeMenu, type Rota } from '$lib/roteador';
import * as base from './base/rotas';
import * as crm from './crm/rotas';
import * as painel from './painel/rotas';
import * as prospeccao from './prospeccao/rotas';
import * as sistema from './sistema/rotas';

const MODULOS: { rotas: Rota[]; criar?: AtalhoCriar[] }[] = [
  painel, base, crm, prospeccao, sistema,
];

/** Todas as rotas. */
export const ROTAS: Rota[] = MODULOS.flatMap((m) => m.rotas);

/** Um item do menu do topo, já com o caminho. */
export type ItemComCaminho = ItemDeMenu & { caminho: string };

/** O menu completo (todos os grupos), na ordem. */
export function menu(): ItemComCaminho[] {
  return ROTAS.filter((r) => r.menu)
    .map((r) => ({ ...(r.menu as ItemDeMenu), caminho: r.padrao }))
    .sort((a, b) => a.ordem - b.ordem);
}

/** Um grupo do menu do topo com os seus itens, na ordem. */
export interface GrupoComItens {
  id: GrupoMenu;
  rotulo: string;
  itens: ItemComCaminho[];
}

/** O menu do topo: os grupos na ordem, cada um com os itens que `mostrar` deixa (grupo vazio sai). */
export function menuPorGrupo(mostrar: (caminho: string) => boolean = () => true): GrupoComItens[] {
  const itens = menu().filter((m) => mostrar(m.caminho));
  return GRUPOS_MENU.map(([id, rotulo]) => ({ id, rotulo, itens: itens.filter((m) => m.grupo === id) })).filter(
    (g) => g.itens.length > 0,
  );
}

/** Atalhos da paleta: as telas do menu, as outras telas com rótulo e os de criação. */
export function atalhosDaPaleta(): { grupo: string; rotulo: string; caminho: string }[] {
  const ir = [
    ...menu().map((m) => ({ grupo: 'Ir para', rotulo: m.caminho === '/' ? 'Hoje (painel do dia)' : m.rotulo, caminho: m.caminho })),
    ...ROTAS.filter((r) => !r.menu && r.paleta).map((r) => ({ grupo: 'Ir para', rotulo: r.paleta as string, caminho: r.padrao })),
  ];
  const novos = MODULOS.flatMap((m) => m.criar ?? []).map((c) => ({ grupo: 'Criar', ...c }));
  return [...ir, ...novos];
}

/** Uma aba de um conjunto de telas irmãs, já com o caminho. */
export type AbaComCaminho = AbaDeSecao & { caminho: string };

/**
 * As abas do conjunto `grupo` (2.42): as telas irmãs na ordem, ex.: `/campanhas` → Campanhas, Personas,
 * Setores. Vale para qualquer tabela de rotas (o Eng ERP usa a mesma função com as rotas dele).
 */
export function abasDoConjunto(grupo: string, rotas: Rota[] = ROTAS): AbaComCaminho[] {
  return rotas
    .filter((r) => r.aba?.grupo === grupo)
    .map((r) => ({ ...(r.aba as AbaDeSecao), caminho: r.padrao }))
    .sort((a, b) => a.ordem - b.ordem);
}

/** As teclas Alt+número das abas que não estão no menu (a Agenda). */
export function teclasDasAbas(): { tecla: string; caminho: string }[] {
  return ROTAS.filter((r) => r.aba?.tecla && !r.menu).map((r) => ({ tecla: r.aba!.tecla!, caminho: r.padrao }));
}
