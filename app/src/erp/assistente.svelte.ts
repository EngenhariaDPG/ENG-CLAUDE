// O assistente da primeira abertura do Eng ERP (fase 7 do acabamento, F7-R05, docs/acabamento/fase-7.md).
//
// Abre sozinho quando a primeira abertura não foi feita (`primeira_abertura_ver`) e o programa ainda
// não está preparado (sem a razão social da empresa). Uma instalação que já está em uso (atualização de
// uma versão anterior) só marca como feita, sem abrir. Terminar ou pular marca como feita; a engrenagem
// (Configurações → Primeira abertura) abre de novo.
import { chamar } from './api';

/** O assistente está aberto. */
export const assistente = $state({ aberto: false });

/** Chamado pelo App ao conectar: abre o assistente se for a primeira abertura de verdade. */
export async function conferirPrimeiraAbertura(): Promise<void> {
  const p = await chamar('primeira_abertura_ver');
  if (p.feita) return;
  const empresa = await chamar('empresa_ver');
  if (empresa?.razao_social?.trim()) {
    // já está em uso: não interrompe quem atualizou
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
