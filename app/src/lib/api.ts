// Os comandos do Eng Comercial, tipados (ADR 0022): `chamar` e `executar` conferem o nome, a entrada
// e a saída de cada comando pelos tipos gerados do Rust (`gerado/api.ts`). O canal em si (Tauri ou
// HTTP) e os utilitários comuns ficam em `canal.ts`, que o Eng ERP também usa.

import type { Comandos } from './gerado/api';
import { chamarCru, tratarErro, noDesktop } from './canal';
import { toast } from './toast.svelte';

export { ErroEng, noDesktop, tratarErro, copiar, escolherArquivos } from './canal';

/** Entrada de um comando tipado: opcional quando nenhum campo é obrigatório. */
type Entrada<K extends keyof Comandos> = {} extends Comandos[K]['entrada']
  ? [args?: Comandos[K]['entrada']]
  : [args: Comandos[K]['entrada']];

/**
 * Chama um comando do núcleo. A entrada e a saída vêm de `Comandos` (gerado do Rust, ADR 0022):
 * um campo errado ou um comando que não existe é erro de compilação.
 */
export async function chamar<K extends keyof Comandos>(cmd: K, ...entrada: Entrada<K>): Promise<Comandos[K]['saida']> {
  return chamarCru<Comandos[K]['saida']>(cmd, (entrada[0] ?? {}) as Record<string, unknown>);
}

/** Executa e mostra toast de sucesso; retorna `null` se der erro (já exibido). */
export async function executar<K extends keyof Comandos>(
  cmd: K,
  args: Comandos[K]['entrada'],
  sucesso?: string,
): Promise<Comandos[K]['saida'] | null> {
  try {
    const r = await (chamar as (c: K, a: Comandos[K]['entrada']) => Promise<Comandos[K]['saida']>)(cmd, args);
    if (sucesso) toast.ok(sucesso);
    return r;
  } catch (e) {
    tratarErro(e);
    return null;
  }
}

/** Abre link externo (WhatsApp, e-mail, site) no programa padrão do computador. */
export async function abrirLink(url: string) {
  if (!noDesktop) {
    window.open(url, '_blank', 'noopener');
    return;
  }
  try {
    await chamar('sistema_abrir', { url });
  } catch (e) {
    tratarErro(e);
  }
}

