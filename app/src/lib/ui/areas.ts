// O painel de áreas do topo (fase 21): o botão Áreas troca os grupos do menu do topo nos dois programas.
// Estas funções puras montam o que o painel mostra a partir dos grupos do menu (`menuPorGrupo()` de cada
// programa), para o componente (`MenuSuperior.svelte`) só desenhar e o teste conferir sem tela.

/** Um item do menu: uma tela com rótulo, ícone comum e a tecla Alt+número, se houver. */
export type ItemDeArea = { caminho: string; rotulo: string; icone: string; tecla?: string };
/** Um grupo do menu, como o `menuPorGrupo()` de cada programa devolve. */
export type GrupoDeAreas = { id: string; rotulo: string; itens: ItemDeArea[] };

/** Uma seção do painel: o título do grupo (só nos grupos de mais de uma tela) e os blocos dela. */
export interface SecaoDeAreas {
  /** a chave da seção, para o `{#each}` */
  id: string;
  /** o título do grupo; `null` nas seções de grupos de uma tela só (o bloco já diz o nome) */
  titulo: string | null;
  itens: ItemDeArea[];
}

/**
 * As seções do painel, na ordem do menu (F21-R02). Um grupo de várias telas vira uma seção com título.
 * Grupos seguidos de uma tela só entram juntos numa seção sem título: o título repetiria o nome do bloco.
 */
export function secoesDasAreas(grupos: GrupoDeAreas[]): SecaoDeAreas[] {
  const secoes: SecaoDeAreas[] = [];
  for (const g of grupos) {
    if (!g.itens.length) continue;
    const ultima = secoes[secoes.length - 1];
    if (g.itens.length > 1) secoes.push({ id: g.id, titulo: g.rotulo, itens: [...g.itens] });
    // grupo de uma tela: junta à seção sem título anterior, ou abre uma nova
    else if (ultima && ultima.titulo === null) ultima.itens.push(g.itens[0]);
    else secoes.push({ id: g.id, titulo: null, itens: [g.itens[0]] });
  }
  return secoes;
}

/**
 * A tela do menu que está aberta (F21-R01), para o nome ao lado do botão Áreas e o destaque no painel.
 * `aberta` é o padrão da rota aberta: a área com esse caminho ganha (Obras, aba de Equipamentos, é "Obras").
 * Senão vale `ativo` (a seção da tela); com mais de um ativo, fica o mais longo. Fora das áreas, `null`.
 */
export function areaAtual(grupos: GrupoDeAreas[], ativo: (caminho: string) => boolean, aberta?: string): ItemDeArea | null {
  const todas = grupos.flatMap((g) => g.itens);
  const exata = aberta ? todas.find((i) => i.caminho === aberta) : undefined;
  if (exata) return exata;
  const ativos = todas.filter((i) => ativo(i.caminho));
  return ativos.sort((a, b) => b.caminho.length - a.caminho.length)[0] ?? null;
}
