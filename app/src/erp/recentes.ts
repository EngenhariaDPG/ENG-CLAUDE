// Projetos recentes, fixados e a tela inicial escolhida (ERP 1.4, ADR 0049). São preferências deste
// computador (como o tema): ficam no armazenamento local da janela. Sem ele (navegador em modo
// privado), tudo funciona igual, só não lembra.

/** Um projeto lembrado (o bastante para mostrar a linha sem consultar o banco). */
export interface ProjetoLembrado {
  id: number;
  codigo: string;
  titulo: string;
  cliente: string;
}

/** As telas que podem abrir primeiro. */
export type TelaInicial = 'hoje' | 'projetos' | 'mapa' | 'ultimo';

export const TELAS_INICIAIS: [TelaInicial, string][] = [
  ['hoje', 'Hoje (o que precisa de você)'],
  ['projetos', 'Projetos'],
  ['mapa', 'Mapa dos projetos'],
  ['ultimo', 'O último projeto aberto'],
];

const CHAVE_RECENTES = 'eng-erp-recentes';
const CHAVE_FIXADOS = 'eng-erp-fixados';
const CHAVE_INICIO = 'eng-erp-tela-inicial';
const MAX_RECENTES = 6;

function ler<T>(chave: string, padrao: T): T {
  try {
    const v = localStorage.getItem(chave);
    return v ? (JSON.parse(v) as T) : padrao;
  } catch {
    return padrao;
  }
}
function gravar(chave: string, v: unknown) {
  try {
    localStorage.setItem(chave, JSON.stringify(v));
  } catch {
    /* sem armazenamento: não lembra */
  }
}

/** Os últimos projetos abertos (o mais novo primeiro). */
export const recentes = (): ProjetoLembrado[] => ler(CHAVE_RECENTES, []);
/** Os projetos fixados (com estrela). */
export const fixados = (): ProjetoLembrado[] => ler(CHAVE_FIXADOS, []);

/** Lembra o projeto aberto (vai para o topo dos recentes; atualiza o título nos fixados). */
export function lembrarProjeto(p: ProjetoLembrado) {
  gravar(CHAVE_RECENTES, [p, ...recentes().filter((x) => x.id !== p.id)].slice(0, MAX_RECENTES));
  const f = fixados();
  if (f.some((x) => x.id === p.id)) gravar(CHAVE_FIXADOS, f.map((x) => (x.id === p.id ? p : x)));
}

/** O projeto está fixado? */
export const fixado = (id: number) => fixados().some((x) => x.id === id);

/** Fixa ou solta o projeto; devolve se ficou fixado. */
export function alternarFixado(p: ProjetoLembrado): boolean {
  const f = fixados();
  const ja = f.some((x) => x.id === p.id);
  gravar(CHAVE_FIXADOS, ja ? f.filter((x) => x.id !== p.id) : [...f, p]);
  return !ja;
}

/** Esquece um projeto (arquivado ou que não abre mais). */
export function esquecerProjeto(id: number) {
  gravar(CHAVE_RECENTES, recentes().filter((x) => x.id !== id));
  gravar(CHAVE_FIXADOS, fixados().filter((x) => x.id !== id));
}

/** A tela que abre primeiro (padrão: Hoje). */
export const telaInicial = (): TelaInicial => ler<TelaInicial>(CHAVE_INICIO, 'hoje');
export const escolherTelaInicial = (t: TelaInicial) => gravar(CHAVE_INICIO, t);

/** O caminho da tela inicial (o "último projeto" sem nenhum lembrado cai em Projetos). */
export function caminhoInicial(): string {
  const t = telaInicial();
  if (t === 'projetos') return '/projetos';
  if (t === 'mapa') return '/projetos/mapa';
  if (t === 'ultimo') {
    const u = recentes()[0];
    return u ? `/projetos/${u.id}` : '/projetos';
  }
  return '/';
}
