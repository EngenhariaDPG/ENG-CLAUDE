// Os programas do Eng e as telas de cada um (ADR 0012; desde a 2.22, ADR 0025, só o Comercial). A janela
// diz qual programa ela é em `window.__ENG_PROGRAMA__` (eng-shell); no navegador, tudo.
// O mesmo registro no lado Rust: `eng-protocolo` (programas) e `eng-core/modulos.rs` (tabelas e comandos).

declare global {
  interface Window {
    __ENG_PROGRAMA__?: string;
    __ENG_ROTA__?: string | null;
  }
}

export type IdPrograma = 'comercial' | 'tudo';

export interface Programa {
  id: IdPrograma;
  nome: string;
  /** Subtítulo na barra lateral. */
  descricao: string;
  /** Tela inicial. */
  inicio: string;
  /** Primeiro trecho das rotas que são deste programa (`empresas` → `#/empresas/...`). */
  secoes: string[];
}

// ADR 0025 (2.22): o Eng é só o Comercial — o `Eng.exe`, com o painel do dia na primeira tela.
export const PROGRAMAS: Programa[] = [
  {
    id: 'comercial',
    nome: 'Eng CRM',
    descricao: 'Clientes e vendas',
    inicio: '/',
    secoes: ['', 'empresas', 'agenda', 'cadastros', 'funil', 'radar', 'oportunidades', 'propostas', 'carteira', 'entradas', 'parceiros', 'licitacoes', 'vendas', 'campanhas', 'personas', 'leads', 'email', 'mapa', 'config/servicos', 'config/obrigacoes'],
  },
];

/** Telas que aparecem em qualquer programa. */
const COMPARTILHADAS = ['config'];

/** Fora das janelas da suíte (navegador, `eng serve`): todas as telas numa janela só. */
const TUDO: Programa = { id: 'tudo', nome: 'Eng CRM', descricao: 'Todas as telas', inicio: '/', secoes: [] };

export function programa(id: string | undefined): Programa {
  return PROGRAMAS.find((p) => p.id === id) ?? TUDO;
}

/** O programa desta janela. No navegador (`eng serve`) é o perfil "tudo". */
export function programaAtual(): Programa {
  return programa(typeof window !== 'undefined' ? window.__ENG_PROGRAMA__ : undefined);
}

function caminhoLimpo(caminho: string): string {
  return caminho.split('?')[0].replace(/^\/+/, '');
}

/**
 * Programa dono de uma rota, ou `null` se ela vale em qualquer programa.
 * Rotas mais específicas primeiro: `config/servicos` é do Comercial, `config` é compartilhada.
 */
export function donoDaRota(caminho: string): IdPrograma | null {
  const c = caminhoLimpo(caminho);
  let melhor: { id: IdPrograma; tamanho: number } | null = null;
  for (const p of PROGRAMAS) {
    for (const s of p.secoes) {
      const casa = s === '' ? c === '' : c === s || c.startsWith(s + '/');
      if (casa && (!melhor || s.length > melhor.tamanho)) melhor = { id: p.id, tamanho: s.length };
    }
  }
  if (melhor) return melhor.id;
  if (COMPARTILHADAS.some((s) => c === s || c.startsWith(s + '/'))) return null;
  return null;
}

/** A rota fica neste programa? (No navegador, tudo fica.) */
export function pertence(p: Programa, caminho: string): boolean {
  if (p.id === 'tudo') return true;
  const dono = donoDaRota(caminho);
  return dono === null || dono === p.id;
}
