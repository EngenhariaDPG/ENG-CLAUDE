// As regras de tela do Eng Obras, fora dos componentes para terem teste: o estado de cada obra (a cor no mapa e a
// etiqueta na lista), o texto da situação e a seleção das obras para a rota.
import type { Filtro, Obra, SituacaoCno } from './gerado/api';

/** O estado da obra para o Denys, na ordem de prioridade: descartada, interesse, visitada, nova, a visitar. */
export type EstadoObra = 'descartada' | 'interesse' | 'visitada' | 'nova' | 'a_visitar';

/** O estado de uma obra. */
export function estadoDa(o: Obra): EstadoObra {
  if (o.marcacao.interesse === 'descartada') return 'descartada';
  if (o.marcacao.interesse === 'interesse') return 'interesse';
  if (o.marcacao.visitada) return 'visitada';
  if (o.nova) return 'nova';
  return 'a_visitar';
}

/** A cor de cada estado (as cores de situação do Eng: cinza, amarelo, verde, azul). */
export const COR: Record<EstadoObra, string> = {
  descartada: '#8a8f98',
  interesse: '#e0a526',
  visitada: '#3fa66b',
  nova: '#4d8ef0',
  a_visitar: '#4d8ef0',
};

/** O nome de cada estado. */
export const NOME_ESTADO: Record<EstadoObra, string> = {
  descartada: 'Descartada',
  interesse: 'Com interesse',
  visitada: 'Visitada',
  nova: 'Nova',
  a_visitar: 'A visitar',
};

/** A situação do CNO como a tela escreve. */
export const NOME_SITUACAO: Record<SituacaoCno, string> = {
  ativa: 'Ativa',
  suspensa: 'Suspensa',
  paralisada: 'Paralisada',
  encerrada: 'Encerrada',
  nula: 'Nula',
  outra: 'Outra',
};

/** As abas da lista, na ordem. */
export const ABAS: { id: Filtro; rotulo: string }[] = [
  { id: 'todas', rotulo: 'Todas' },
  { id: 'novas', rotulo: 'Novas' },
  { id: 'nao_visitadas', rotulo: 'A visitar' },
  { id: 'visitadas', rotulo: 'Visitadas' },
  { id: 'interesse', rotulo: 'Com interesse' },
  { id: 'descartadas', rotulo: 'Descartadas' },
  { id: 'sumidas', rotulo: 'Saíram da base' },
];

/** Liga ou desliga uma obra na seleção (a ordem de escolha fica). */
export function alternar(selecionadas: string[], cno: string): string[] {
  return selecionadas.includes(cno) ? selecionadas.filter((c) => c !== cno) : [...selecionadas, cno];
}

/** Move a obra da posição `de` uma casa para cima (-1) ou para baixo (+1). */
export function mover<T>(l: T[], de: number, passo: -1 | 1): T[] {
  const para = de + passo;
  if (para < 0 || para >= l.length) return l;
  const n = [...l];
  [n[de], n[para]] = [n[para], n[de]];
  return n;
}

/** A área como a tela escreve ("1.500 m²"). */
export function area(o: Obra): string {
  if (o.area == null) return '—';
  return `${o.area.toLocaleString('pt-BR', { maximumFractionDigits: 0 })} ${o.unidade?.toLowerCase().includes('m') ? 'm²' : (o.unidade ?? '')}`.trim();
}

/** O link do Google Maps de uma obra só (o ponto, ou o endereço quando não há ponto). */
export function linkDaObra(o: Obra): string {
  if (o.lat != null && o.lon != null && !o.aproximado) {
    return `https://www.google.com/maps/search/?api=1&query=${o.lat.toFixed(6)},${o.lon.toFixed(6)}`;
  }
  const q = [o.endereco, o.municipio, o.uf].filter(Boolean).join(', ');
  return `https://www.google.com/maps/search/?api=1&query=${encodeURIComponent(q)}`;
}
