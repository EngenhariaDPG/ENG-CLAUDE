// O que o ERP entrega às telas do complemento ao montar (ADR 0041, item 6): chamar os comandos (o ERP
// repassa os `fin_*`), mostrar erro e aviso no jeito do ERP e navegar para uma tela do ERP. As telas
// usam só isto para falar com o mundo: nada de importar o canal do ERP.

import type { Comandos } from './gerado/api';

/** O contexto que o ERP passa em `montar(elemento, contexto)`. */
export interface ContextoFinanceiro {
  /** Chama um comando no ERP (os `fin_*` ele repassa ao complemento). */
  chamar(cmd: string, args?: Record<string, unknown>): Promise<unknown>;
  /** Mostra o erro como o ERP mostra e devolve o campo recusado (validação). */
  tratarErro(e: unknown): string | undefined;
  /** Mostra um aviso de sucesso. */
  ok(mensagem: string): void;
  /** Abre uma tela do ERP (`/contratos/3`). */
  ir(caminho: string): void;
  /**
   * O ERP 1.5 em diante tem as contas e o plano de contas nas Configurações dele (F3-R12): sem a aba
   * Cadastros aqui. O ERP antigo não manda isto, e a aba continua.
   */
  configuracoes?: boolean;
}

let atual: ContextoFinanceiro | null = null;

/** Guarda o contexto (o `montar` chama). */
export function definirContexto(c: ContextoFinanceiro) {
  atual = c;
}

/** O contexto de agora. */
export function contexto(): ContextoFinanceiro {
  if (!atual) throw new Error('telas do Financeiro sem o contexto do ERP');
  return atual;
}

/** Entrada de um comando tipado: opcional quando nenhum campo é obrigatório. */
type Entrada<K extends keyof Comandos> = {} extends Comandos[K]['entrada']
  ? [args?: Comandos[K]['entrada']]
  : [args: Comandos[K]['entrada']];

/** Chama um comando do complemento, tipado pelos tipos gerados do Rust (`gerado/api.ts`). */
export async function chamar<K extends keyof Comandos>(cmd: K, ...entrada: Entrada<K>): Promise<Comandos[K]['saida']> {
  return (await contexto().chamar(cmd, (entrada[0] ?? {}) as Record<string, unknown>)) as Comandos[K]['saida'];
}

/** Chama e mostra o aviso; devolve `null` se deu erro (já mostrado). */
export async function executar<K extends keyof Comandos>(
  cmd: K,
  args: Comandos[K]['entrada'],
  sucesso?: string,
): Promise<Comandos[K]['saida'] | null> {
  try {
    const r = (await contexto().chamar(cmd, args as Record<string, unknown>)) as Comandos[K]['saida'];
    if (sucesso) contexto().ok(sucesso);
    return r;
  } catch (e) {
    contexto().tratarErro(e);
    return null;
  }
}

/** O tratamento de erro do ERP, para o `Formulario` do kit. */
export const tratar = (e: unknown) => contexto().tratarErro(e);

/** Abre um link (WhatsApp, e-mail) pelo ERP; no navegador, numa aba nova. */
export async function abrirLink(url: string) {
  try {
    await contexto().chamar('sistema_abrir', { url });
  } catch {
    window.open(url, '_blank', 'noopener');
  }
}

/** Mostra o arquivo no Explorador do Windows, pelo ERP. */
export async function mostrarArquivo(caminho: string) {
  try {
    await contexto().chamar('sistema_abrir_pasta', { caminho });
  } catch (e) {
    contexto().tratarErro(e);
  }
}
