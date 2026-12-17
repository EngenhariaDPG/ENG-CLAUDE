// Faixas de valor com nome (fase 25 e JF Obras): "Pequena até 500 m²", "Até R$ 100 mil"… A última faixa não tem
// limite. Comum ao Eng CRM (obras do CNO, capital social) e ao JF Obras; a unidade vem de quem chama.

/** Uma faixa: o nome e até quanto vai (vazio = sem limite, a última). */
export interface FaixaComNome {
  nome: string;
  ate?: number | null;
}

/** O recorte de uma faixa ou dos limites digitados: acima de tanto, até tanto (vazio = sem limite). */
export interface Recorte {
  acima_de: number | null;
  ate: number | null;
}

/** O tamanho escolhido num filtro: todos, uma faixa (pelo número) ou os limites digitados. */
export type Escolha = { modo: 'todos' } | { modo: 'faixa'; faixa: number } | { modo: 'livre'; acima_de: number | null; ate: number | null };

/** Um número como a tela escreve ("2.000"). */
const n = (v: number) => v.toLocaleString('pt-BR', { maximumFractionDigits: 0 });

/** A faixa do valor (a primeira cujo limite cobre o valor); `null` sem valor. */
export function faixaDe(valor: number | null | undefined, faixas: FaixaComNome[]): string | null {
  if (valor == null || !faixas.length) return null;
  return (faixas.find((f) => f.ate == null || valor <= f.ate) ?? faixas[faixas.length - 1]).nome;
}

/** O recorte de uma faixa: acima do limite da anterior, até o limite dela. */
export function recorteDaFaixa(faixas: FaixaComNome[], i: number): Recorte {
  return { acima_de: i > 0 ? (faixas[i - 1].ate ?? null) : null, ate: faixas[i]?.ate ?? null };
}

/** A faixa como o seletor escreve: "Média (500 a 2.000 m²)"; `prefixo` vai antes dos números ("R$ "). */
export function rotuloDaFaixa(faixas: FaixaComNome[], i: number, unidade = '', prefixo = ''): string {
  const { acima_de, ate } = recorteDaFaixa(faixas, i);
  const u = unidade ? ` ${unidade}` : '';
  const v = (x: number) => `${prefixo}${n(x)}`;
  const limites = acima_de == null ? `até ${v(ate ?? 0)}${u}` : ate == null ? `acima de ${v(acima_de)}${u}` : `${v(acima_de)} a ${v(ate)}${u}`;
  return `${faixas[i].nome} (${limites})`;
}

/** O recorte que vai para o servidor (vazio = todos). */
export function recorteDa(e: Escolha, faixas: FaixaComNome[]): Recorte | null {
  if (e.modo === 'faixa') return recorteDaFaixa(faixas, e.faixa);
  if (e.modo === 'livre' && (e.acima_de != null || e.ate != null)) return { acima_de: e.acima_de, ate: e.ate };
  return null;
}

/** Uma faixa nova antes da última, com o dobro do limite da anterior (quem usa ajusta). */
export function novaFaixa<T extends FaixaComNome>(l: T[], padrao: number): FaixaComNome[] {
  const anterior = l.length > 1 ? (l[l.length - 2].ate ?? 0) : 0;
  return [...l.slice(0, -1), { nome: `Faixa ${l.length + 1}`, ate: anterior ? anterior * 2 : padrao }, l[l.length - 1]];
}

/** Um número digitado ("1.500", "1500,5"); vazio ou estranho = sem limite. */
export function numeroDigitado(texto: string): number | null {
  const v = Number(texto.trim().replace(/\./g, '').replace(',', '.'));
  return texto.trim() === '' || !Number.isFinite(v) ? null : v;
}
