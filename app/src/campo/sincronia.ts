// A sincronia com o aviso na tela (fase 8; fase 15: usada no "Para enviar" e logo depois de parear): manda tudo,
// baixa a cópia nova e diz o que aconteceu (o que foi, o que o ERP recusou, os arquivos que ficaram para depois).

import { toast } from '$lib/toast.svelte';
import { textoDoErro } from './nativo';
import { sincronizar, visao } from './nucleo.svelte';
import { descrever } from './visao';

/** Sincroniza e avisa; o erro vira aviso (não sobe). */
export async function sincronizarAgora(): Promise<void> {
  try {
    const r = await sincronizar();
    const partes = [`${r.enviadas} inspeção(ões) enviada(s)`];
    if (r.mudancas) partes.push(`${r.mudancas} mudança(s) para importar no ERP`);
    if (r.falharam) partes.push(`${r.falharam} com erro`);
    if (r.arquivosComErro) partes.push(`${r.arquivosComErro} arquivo(s) para baixar na próxima`);
    toast.ok(`${partes.join('; ')}; dados atualizados`);
    const v = visao();
    if (r.recusadas.length) toast.erro(`O ERP recusou ${r.recusadas.length} mudança(s): ${r.recusadas.map((m) => descrever(m.mudanca, v)).join('; ')}`);
  } catch (e) {
    toast.erro(textoDoErro(e));
  }
}
