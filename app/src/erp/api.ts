// Os comandos do Eng ERP, tipados pelos tipos gerados do Rust (`gerado/api.ts`, do `eng-erp-nucleo`):
// um nome de comando ou campo errado é erro de compilação. O canal (Tauri ou HTTP) é o mesmo do
// Comercial (`$lib/canal`).

import type { Comandos } from './gerado/api';
import { chamarCru, noDesktop, tratarErro } from '$lib/canal';
import { toast } from '$lib/toast.svelte';

export { tratarErro, copiar, noDesktop } from '$lib/canal';

/** Entrada de um comando tipado: opcional quando nenhum campo é obrigatório. */
type Entrada<K extends keyof Comandos> = {} extends Comandos[K]['entrada']
  ? [args?: Comandos[K]['entrada']]
  : [args: Comandos[K]['entrada']];

/** Chama um comando do núcleo do ERP. */
export async function chamar<K extends keyof Comandos>(cmd: K, ...entrada: Entrada<K>): Promise<Comandos[K]['saida']> {
  return chamarCru<Comandos[K]['saida']>(cmd, (entrada[0] ?? {}) as Record<string, unknown>);
}

/** Executa e mostra o aviso de sucesso; devolve `null` se der erro (já mostrado). */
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

/** Abre um link externo (WhatsApp, e-mail) no programa padrão; no navegador, numa aba nova. */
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
