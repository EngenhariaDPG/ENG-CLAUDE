// O relatório de funcionamento na tela (fase 26, F26-R01): o filtro das abas e da busca, e as cores dos estados.
import type { ItemRelatorio, SecaoRelatorio } from '$lib/tipos';

/** As abas: tudo, só o que precisa de atenção (falhas e atenções) e só as falhas. */
export type AbaRelatorio = 'tudo' | 'problemas' | 'falhas';

/** O item passa pela aba? */
export function naAba(i: ItemRelatorio, aba: AbaRelatorio): boolean {
  if (aba === 'falhas') return i.estado === 'falha';
  if (aba === 'problemas') return i.estado === 'falha' || i.estado === 'atencao';
  return true;
}

/** As seções com os itens da aba e da busca (no nome, no valor ou no detalhe); seção vazia some. */
export function filtrarSecoes(secoes: SecaoRelatorio[], aba: AbaRelatorio, busca: string): SecaoRelatorio[] {
  const t = busca.trim().toLowerCase();
  return secoes
    .map((s) => ({
      ...s,
      itens: s.itens.filter((i) => naAba(i, aba) && (!t || `${i.nome} ${i.valor} ${i.detalhe}`.toLowerCase().includes(t))),
    }))
    .filter((s) => s.itens.length > 0);
}

/** A cor da bolinha do estado (as classes do tema). */
export function corDoEstado(estado: string): string {
  return estado === 'ok' ? 'bg-ok' : estado === 'falha' ? 'bg-perigo' : estado === 'atencao' ? 'bg-alerta' : 'bg-texto-3';
}

/** O nome do estado para quem lê. */
export function nomeDoEstado(estado: string): string {
  return estado === 'ok' ? 'OK' : estado === 'falha' ? 'Falha' : estado === 'atencao' ? 'Atenção' : 'Informação';
}

/** A pasta do arquivo (para abrir no Explorer). */
export function pastaDoArquivo(arquivo: string): string {
  const i = Math.max(arquivo.lastIndexOf('/'), arquivo.lastIndexOf('\\'));
  return i > 0 ? arquivo.slice(0, i) : arquivo;
}
