// A sincronia com o aviso na tela (fase 8; fase 15: usada no "Para enviar" e logo depois de parear): manda tudo,
// baixa a cópia nova e diz o que aconteceu (o que foi, o que o ERP recusou, os arquivos que ficaram para depois).
// Fase 32 (F32-R01): o mesmo aviso para "Enviar tudo para um computador novo".

import { toast } from '$lib/toast.svelte';
import { textoDoErro } from './nativo';
import { campo, reenviarTudo, sincronizar, visao, type ResultadoSincronia } from './nucleo.svelte';
import { descrever } from './visao';

/** Sincroniza e avisa; o erro vira aviso (não sobe). */
export const sincronizarAgora = () => avisar(sincronizar);

/** [F32-R01] Manda tudo de novo para o ERP pareado agora (o computador novo) e avisa. */
export async function reenviarAgora(): Promise<void> {
  await avisar(reenviarTudo);
  // as que citam um cadastro do computador antigo ficaram no celular, com o motivo em "Para enviar"
  const presas = campo.mudancas.filter((m) => m.enviada && m.erro?.startsWith('Não foi')).length;
  if (presas) toast.erro(`${presas} mudança(s) citam cadastros do computador antigo e ficaram no celular: veja em "Para enviar"`);
}

/** Faz a sincronia e diz o que aconteceu. */
async function avisar(fazer: () => Promise<ResultadoSincronia>): Promise<void> {
  try {
    const r = await fazer();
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
