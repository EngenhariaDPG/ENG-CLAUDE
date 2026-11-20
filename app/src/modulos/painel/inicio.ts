// A tela que abre primeiro no Eng CRM (2.43, F4-R03, docs/acabamento/fase-4.md), igual à do ERP
// (`erp/recentes.ts`): Hoje, Funil, Empresas ou a última oportunidade aberta. É preferência deste
// computador (como o tema): fica no armazenamento local da janela. Sem ele (modo privado), abre o Hoje.

/** As telas que podem abrir primeiro. */
export type TelaInicialCrm = 'hoje' | 'funil' | 'empresas' | 'ultima';

export const TELAS_INICIAIS_CRM: [TelaInicialCrm, string][] = [
  ['hoje', 'Hoje (o que precisa de você)'],
  ['funil', 'Funil'],
  ['empresas', 'Empresas'],
  ['ultima', 'A última oportunidade aberta'],
];

const CHAVE_INICIO = 'eng-crm-tela-inicial';
const CHAVE_ULTIMA = 'eng-crm-ultima-oportunidade';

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

/** A tela escolhida (padrão: Hoje). */
export const telaInicialCrm = (): TelaInicialCrm => ler<TelaInicialCrm>(CHAVE_INICIO, 'hoje');
export const escolherTelaInicialCrm = (t: TelaInicialCrm) => gravar(CHAVE_INICIO, t);

/** Lembra a oportunidade aberta (a ficha chama ao abrir). */
export const lembrarOportunidade = (id: number) => gravar(CHAVE_ULTIMA, id);

/** O caminho da tela inicial ("a última oportunidade" sem nenhuma lembrada cai no Funil). */
export function caminhoInicialCrm(): string {
  const t = telaInicialCrm();
  if (t === 'funil') return '/funil';
  if (t === 'empresas') return '/empresas';
  if (t === 'ultima') {
    const id = ler<number | null>(CHAVE_ULTIMA, null);
    return id ? `/oportunidades/${id}` : '/funil';
  }
  return '/';
}
