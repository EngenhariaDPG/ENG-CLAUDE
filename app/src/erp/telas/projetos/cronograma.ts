// As contas da tela do cronograma (1.2) que não precisam do servidor: escrever e ler as dependências
// no jeito do MS Project ("2;3II+1": depende da linha 2 e começa um dia depois que a linha 3 começa),
// criar, recuar, avançar, mover e tirar etapas. As datas, o caminho crítico e os grupos o servidor
// calcula (`projeto_calcular`).

import type { Dependencia, Etapa, TipoDependencia } from '../../gerado/api';

/** Uma etapa nova com o próximo id (o marco tem duração 0). */
export function novaEtapa(etapas: Etapa[], nome: string, marco = false, nivel = 0): Etapa {
  const id = etapas.reduce((m, e) => Math.max(m, e.id), 0) + 1;
  return {
    id, nome, nivel, duracao: marco ? 0 : 1, inicio_fixo: null, depende_de: [], percentual: 0, iniciada_em: null,
    concluida_em: null, responsavel: null, base_inicio: null, base_fim: null, observacao: null,
  };
}

/** "2;3II+1": as dependências pelos números das linhas (TI, o comum, não aparece). */
export function textoDependencias(deps: Dependencia[], etapas: Etapa[]): string {
  return deps
    .map((d) => {
      const linha = etapas.findIndex((e) => e.id === d.etapa) + 1;
      const tipo = d.tipo === 'ti' ? '' : d.tipo.toUpperCase();
      const folga = d.folga ? (d.folga > 0 ? `+${d.folga}` : String(d.folga)) : '';
      return `${linha}${tipo}${folga}`;
    })
    .join(';');
}

/** Lê "2;3II+1" (números das linhas, TI/II/TT, folga em dias); devolve o erro em texto se não der. */
export function lerDependencias(texto: string, etapas: Etapa[], propria: number): Dependencia[] | string {
  const l: Dependencia[] = [];
  for (const parte of texto.split(/[;,\s]+/).filter(Boolean)) {
    const m = /^(\d+)(TI|II|TT)?([+-]\d+)?$/i.exec(parte.trim());
    if (!m) return `"${parte}": use o número da linha, como 2, 3II ou 4+2`;
    const e = etapas[Number(m[1]) - 1];
    if (!e) return `Não há a linha ${m[1]}`;
    if (e.id === propria) return 'A etapa não depende de si mesma';
    const tipo = ((m[2] ?? 'ti').toLowerCase()) as TipoDependencia;
    l.push({ etapa: e.id, tipo, folga: Number(m[3] ?? 0) });
  }
  return l;
}

/** Quais linhas são grupo (a seguinte está mais recuada). */
export function grupos(etapas: Etapa[]): boolean[] {
  return etapas.map((e, i) => (etapas[i + 1]?.nivel ?? -1) > e.nivel);
}

/** Recua (+1) ou avança (−1) a etapa e as de dentro dela, se o recuo continuar em ordem. */
export function mudarNivel(etapas: Etapa[], i: number, delta: 1 | -1): Etapa[] {
  const e = etapas[i];
  if (!e) return etapas;
  const novo = e.nivel + delta;
  const acima = i === 0 ? -1 : etapas[i - 1].nivel;
  if (novo < 0 || novo > 5 || (delta === 1 && (i === 0 || novo > acima + 1))) return etapas;
  // as de dentro (mais recuadas logo abaixo) vão junto
  let fim = i + 1;
  while (fim < etapas.length && etapas[fim].nivel > e.nivel) fim++;
  const l = etapas.map((x) => ({ ...x }));
  for (let j = i; j < fim; j++) l[j].nivel = Math.max(0, l[j].nivel + delta);
  // quem vira grupo não pode ter dependências (ligue as de dentro)
  grupos(l).forEach((g, j) => g && (l[j].depende_de = []));
  return l;
}

/** Sobe (−1) ou desce (+1) a etapa uma linha. */
export function mover(etapas: Etapa[], i: number, delta: 1 | -1): Etapa[] {
  const j = i + delta;
  if (j < 0 || j >= etapas.length) return etapas;
  const l = [...etapas];
  [l[i], l[j]] = [l[j], l[i]];
  if (l[0].nivel !== 0) return etapas;
  return l;
}

/** Tira a etapa (e as dependências que apontavam para ela). */
export function tirar(etapas: Etapa[], i: number): Etapa[] {
  const id = etapas[i]?.id;
  return etapas.filter((_, j) => j !== i).map((e) => ({ ...e, depende_de: e.depende_de.filter((d) => d.etapa !== id) }));
}
