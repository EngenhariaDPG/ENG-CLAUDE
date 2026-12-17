// O canal do Eng Obras com o núcleo Rust (`eng-obras`): o mesmo `chamar` do Eng (comando Tauri `chamar` na janela,
// POST /api/<cmd> no navegador dos testes), com os tipos gerados do Rust (`gerado/api.ts`).
import type { Comandos } from './gerado/api';
import { chamarCru, invocar, noDesktop, tratarErro } from '$lib/canal';

export { tratarErro, noDesktop };

/** Entrada de um comando tipado: opcional quando nenhum campo é obrigatório. */
type Entrada<K extends keyof Comandos> = {} extends Comandos[K]['entrada']
  ? [args?: Comandos[K]['entrada']]
  : [args: Comandos[K]['entrada']];

/** Chama um comando do Eng Obras (entrada e saída conferidas pelo TypeScript). */
export async function chamar<K extends keyof Comandos>(cmd: K, ...entrada: Entrada<K>): Promise<Comandos[K]['saida']> {
  return chamarCru<Comandos[K]['saida']>(cmd, (entrada[0] ?? {}) as Record<string, unknown>);
}

/** Abre um endereço (a rota no Google Maps) no navegador do computador. */
export async function abrirLink(url: string) {
  if (!noDesktop) {
    window.open(url, '_blank', 'noopener');
    return;
  }
  try {
    await invocar('abrir_link', { url });
  } catch (e) {
    tratarErro(e);
  }
}
