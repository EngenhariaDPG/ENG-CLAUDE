// O assistente da primeira abertura do Eng CRM (fase 7 do acabamento, F7-R06, docs/acabamento/fase-7.md),
// no molde do assistente do Eng ERP (`$lib/ui/assistente/MoldeAssistente.svelte`).
//
// Abre sozinho quando a primeira abertura não foi feita (`primeira_abertura_ver`) e o escritório ainda
// não tem a razão social. Quem já usa o Eng CRM (atualizou de uma versão anterior) não é interrompido:
// só marca como feita. Terminar ou pular marca como feita; a engrenagem abre de novo.
import { chamar } from '$lib/api';

/** O assistente está aberto. */
export const assistente = $state({ aberto: false });

/** Chamado pelo App ao conectar: abre o assistente se for a primeira abertura de verdade. */
export async function conferirPrimeiraAbertura(): Promise<void> {
  const p = await chamar('primeira_abertura_ver');
  if (p.feita) return;
  const esc = await chamar('escritorio_ver');
  if (esc.razao_social?.trim()) {
    await chamar('primeira_abertura_marcar', { feita: true });
    return;
  }
  assistente.aberto = true;
}

/** Abre o assistente de novo (pela engrenagem). */
export function abrirAssistente(): void {
  assistente.aberto = true;
}

/** Terminou ou pulou: marca a primeira abertura como feita e fecha. */
export async function fecharAssistente(): Promise<void> {
  await chamar('primeira_abertura_marcar', { feita: true });
  assistente.aberto = false;
}
