<script lang="ts">
  // A importação do antigo Eng Gestão como janela que aparece uma vez só (1.0, pedido do Denys): com a
  // integração ligada e nada importado ainda, o ERP pergunta se quer trazer os contratos ativos e as
  // contas em aberto. Importou, nunca mais aparece. "Agora não" fecha até o programa abrir de novo.
  import { onMount } from 'svelte';
  import { chamar, executar } from '../api';
  import type { PreviaLegado, ResumoLegado } from '../gerado/api';
  import Modal from '$lib/ui/Modal.svelte';

  let { onimportado }: { onimportado?: () => void } = $props();
  const CHAVE = 'eng-erp-gestao-depois';
  let previa = $state<PreviaLegado | null>(null);
  let aberto = $state(false);
  let ocupado = $state(false);
  let feito = $state<ResumoLegado | null>(null);

  onMount(async () => {
    try {
      if (sessionStorage.getItem(CHAVE)) return;
    } catch {
      /* sem storage: pergunta */
    }
    try {
      previa = await chamar('crm_previa_legado');
      aberto = previa !== null;
    } catch {
      /* integração desligada ou o Eng CRM fechado: pergunta outra hora */
    }
  });
  async function importar() {
    ocupado = true;
    feito = await executar('crm_importar_legado', {}, 'Eng Gestão importado');
    ocupado = false;
  }
  /** Fecha o resumo; quem usa recarrega a tela (a janela não volta: já foi importado). */
  function fechar() {
    aberto = false;
    onimportado?.();
  }
  function depois() {
    try {
      sessionStorage.setItem(CHAVE, '1');
    } catch {
      /* sem storage */
    }
    aberto = false;
  }
</script>

<Modal bind:aberto titulo="Dados do antigo Eng Gestão" largura="max-w-lg">
  <div class="space-y-3 p-4 text-[13px]">
    {#if feito}
      <p>{feito.contratos} contrato(s) e {feito.titulos} conta(s) importados; {feito.clientes} cliente(s) conferidos.</p>
      {#if feito.contratos_fora.length}<p class="text-[12px] text-texto-2">Ficaram de fora: {feito.contratos_fora.join('; ')}.</p>{/if}
      {#if feito.titulos_fora}<p class="text-[12px] text-texto-2">{feito.titulos_fora} conta(s) paga(s), cancelada(s) ou sem o Financeiro instalado.</p>{/if}
      <p class="text-[12px] text-texto-2">Os contratos entraram em <b>rascunho</b>, continuando do mês que vem: confira e ative cada um em Orçamentos e contratos → Contratos.</p>
      <div class="flex justify-end"><button class="btn btn-primario" onclick={fechar}>Fechar</button></div>
    {:else if previa}
      <p>O Eng CRM ainda guarda os dados do antigo <b>Eng Gestão</b>: <b>{previa.contratos}</b> contrato(s) ativo(s) e <b>{previa.titulos}</b> conta(s) em aberto.</p>
      <p class="text-[12px] text-texto-2">Os contratos entram em rascunho, continuando do mês que vem (você confere e ativa); as contas em aberto vão para o Financeiro. Isso é feito uma vez só.</p>
      <div class="flex justify-end gap-2">
        <button class="btn btn-fantasma" disabled={ocupado} onclick={depois}>Agora não</button>
        <button class="btn btn-primario" disabled={ocupado} onclick={importar}>{ocupado ? 'Importando…' : 'Importar agora'}</button>
      </div>
    {/if}
  </div>
</Modal>
