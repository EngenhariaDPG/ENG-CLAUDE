// O perfil das empresas da base da Receita (fase 25, F25-R02): contato, idade, capital social (com as faixas da
// configuração), estabelecimentos, natureza jurídica, bairro e CEP. A campanha nova e a lista da base (F25-R03) usam
// o mesmo perfil: aqui ficam a forma do formulário (textos, como a tela digita) e a conversão para os filtros.
import type { Faixa, Filtros } from '$lib/tipos';
import { numeroDigitado, recorteDaFaixa } from '$lib/faixas';

/** Os grupos de natureza jurídica (os mesmos de `NATUREZAS` no Rust). */
export const NATUREZAS: [string, string][] = [
  ['limitada', 'Sociedade limitada'],
  ['sa', 'Sociedade anônima'],
  ['individual', 'Empresário individual e EIRELI'],
  ['cooperativa', 'Cooperativa'],
  ['associacao', 'Associação e fundação'],
  ['condominio', 'Condomínio edilício'],
  ['publica', 'Órgão e empresa pública'],
  ['simples', 'Sociedade simples'],
];

/** O perfil como o formulário guarda (textos, para os campos ficarem vazios). */
export interface Perfil {
  contato: string;
  idade_min: string;
  idade_max: string;
  capital_min: string;
  capital_max: string;
  estab_min: string;
  estab_max: string;
  naturezas: string[];
  bairros: string;
  cep: string;
}

/** O perfil vazio (nenhum filtro). */
export function perfilVazio(): Perfil {
  return { contato: '', idade_min: '', idade_max: '', capital_min: '', capital_max: '', estab_min: '', estab_max: '', naturezas: [], bairros: '', cep: '' };
}

/** O campo como texto: um campo numérico do navegador pode entregar número ou null no lugar do texto. */
const texto = (v: unknown) => (v == null ? '' : String(v));

/** Um número inteiro digitado (vazio = sem filtro). */
const inteiroOuNada = (t: string) => {
  const n = numeroDigitado(texto(t));
  return n == null ? null : Math.round(n);
};

/** Um valor em R$ digitado ("50.000" ou "50000,00") como o servidor lê (texto com ponto decimal); vazio = sem filtro. */
const dinheiro = (t: string) => {
  const n = numeroDigitado(texto(t));
  return n == null ? null : String(n);
};

/** O perfil como os campos dos filtros. */
export function perfilParaFiltros(p: Perfil): Pick<Filtros, 'contato' | 'idade_min_anos' | 'idade_max_anos' | 'capital_min' | 'capital_max' | 'estabelecimentos_min' | 'estabelecimentos_max' | 'naturezas' | 'bairros' | 'cep_prefixo'> {
  return {
    contato: p.contato || null,
    idade_min_anos: inteiroOuNada(p.idade_min) || null,
    idade_max_anos: inteiroOuNada(p.idade_max) || null,
    capital_min: dinheiro(p.capital_min),
    capital_max: dinheiro(p.capital_max),
    estabelecimentos_min: inteiroOuNada(p.estab_min),
    estabelecimentos_max: inteiroOuNada(p.estab_max),
    naturezas: p.naturezas,
    bairros: texto(p.bairros).trim() || null,
    cep_prefixo: texto(p.cep).replace(/\D/g, '') || null,
  };
}

/** O perfil de filtros guardados (um segmento, a lista da base). */
export function perfilDosFiltros(f: Partial<Filtros>): Perfil {
  const t = (v: number | string | null | undefined) => (v == null ? '' : String(v));
  return {
    contato: f.contato ?? '',
    idade_min: t(f.idade_min_anos),
    idade_max: t(f.idade_max_anos),
    // o servidor usa ponto decimal; o campo, vírgula (o ponto ali é o do milhar)
    capital_min: t(f.capital_min).replace('.', ','),
    capital_max: t(f.capital_max).replace('.', ','),
    estab_min: t(f.estabelecimentos_min),
    estab_max: t(f.estabelecimentos_max),
    naturezas: [...(f.naturezas ?? [])],
    bairros: f.bairros ?? '',
    cep: f.cep_prefixo ?? '',
  };
}

/** Escolher uma faixa de capital preenche o mínimo e o máximo dela (o Denys ainda pode mudar os números). */
export function aplicarFaixaDeCapital(p: Perfil, faixas: Faixa[], i: number): Perfil {
  const r = recorteDaFaixa(faixas, i);
  return { ...p, capital_min: r.acima_de == null ? '' : String(r.acima_de), capital_max: r.ate == null ? '' : String(r.ate) };
}

/** [F10-R05, F27-R06] As bases do público da campanha, na ordem da tela (os códigos do servidor). */
export const BASES_FILTRO: [string, string][] = [
  ['cno', 'Com obra ativa no CNO (construtoras)'],
  ['semad', 'Com licença ambiental em MG (Semad)'],
  ['ibama_ctf', 'Com atividade poluidora (CTF do IBAMA)'],
  ['sif', 'Inspeção federal de alimentos (SIF)'],
  ['rntrc', 'Transportadoras de carga (RNTRC)'],
  ['cadastur', 'Hotéis e pousadas (Cadastur)'],
  ['cnes_equip', 'Saúde com ar central, gerador ou oxigênio (CNES)'],
  ['inep_escolas', 'Escolas privadas (Censo Escolar)'],
  ['pgfn', 'Com dívida ativa da União (PGFN)'],
];

/** Marca ou desmarca a base na lista. */
export function alternarBase(lista: string[], k: string): string[] {
  return lista.includes(k) ? lista.filter((b) => b !== k) : [...lista, k];
}
