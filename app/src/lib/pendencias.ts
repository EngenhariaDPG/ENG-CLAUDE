// "Precisa de você" comum aos dois programas (2.43 / ERP 1.5, F4-R01 e F4-R03): o formato de uma
// pendência e a ordem da lista. Cada programa junta as suas (o ERP em `erp/hoje.ts`, o CRM em
// `modulos/painel/hoje.ts`); a tela Hoje e o sininho (`$lib/ui/Sininho.svelte`) só mostram.

/** Quão urgente: `perigo` (passou do prazo), `alerta` (vence logo), `normal` (para saber). */
export type Gravidade = 'perigo' | 'alerta' | 'normal';

/** Uma linha do "Precisa de você". */
export interface Pendencia {
  /** Chave única (para a lista). */
  chave: string;
  gravidade: Gravidade;
  /** O que é (curto, começa pelo assunto). */
  titulo: string;
  /** De quem / detalhe. */
  detalhe: string;
  /** Rótulo do botão. */
  acao: string;
  /** A tela que resolve (caminho da rota, sem o `#`). */
  caminho: string;
}

/** A cor do ponto de cada gravidade (classes do tema). */
export const COR_GRAVIDADE: Record<Gravidade, string> = { perigo: 'bg-perigo', alerta: 'bg-alerta', normal: 'bg-texto-3' };

/** A lista na ordem: passou do prazo, vence logo, para saber (a ordem de entrada vale dentro de cada grupo). */
export function ordenar(l: Pendencia[]): Pendencia[] {
  const ordem: Record<Gravidade, number> = { perigo: 0, alerta: 1, normal: 2 };
  return [...l].sort((a, b) => ordem[a.gravidade] - ordem[b.gravidade]);
}

/** "1 contato" / "3 contatos". */
export const plural = (n: number, um: string, varios: string) => `${n} ${n === 1 ? um : varios}`;
