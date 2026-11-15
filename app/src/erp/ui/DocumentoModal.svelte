<script lang="ts">
  // Um documento do ERP (proposta, contrato, termo aditivo) como o cliente vai ver: o HTML vem do
  // servidor e aparece num quadro, com "Imprimir / salvar em PDF". Na janela de impressão, escolha
  // "Salvar como PDF" para anexar no WhatsApp ou no e-mail.
  import { tratarErro } from '../api';
  import Modal from '$lib/ui/Modal.svelte';

  let {
    aberto = $bindable(false),
    titulo,
    carregar,
    aviso = '',
  }: { aberto?: boolean; titulo: string; carregar: () => Promise<string>; aviso?: string } = $props();
  let html = $state<string | null>(null);
  let quadro = $state<HTMLIFrameElement | undefined>();

  // busca o HTML de novo a cada vez que abre (mostra sempre o estado atual)
  $effect(() => {
    if (!aberto) return;
    html = null;
    carregar()
      .then((h) => (html = h))
      .catch(tratarErro);
  });
  function imprimir() {
    quadro?.contentWindow?.focus();
    quadro?.contentWindow?.print();
  }
</script>

<Modal bind:aberto {titulo} largura="max-w-4xl">
  {#if aviso}<p class="mb-2 text-[12px] text-texto-2">{aviso}</p>{/if}
  {#if html === null}
    <p class="text-[13px] text-texto-3">Montando o documento…</p>
  {:else}
    <iframe bind:this={quadro} title={titulo} srcdoc={html} class="h-[70vh] w-full rounded-[2px] border border-borda bg-white"></iframe>
  {/if}
  {#snippet rodape()}
    <span class="mr-auto text-[12px] text-texto-3">Na impressão, escolha “Salvar como PDF” para anexar.</span>
    <button class="btn" onclick={() => (aberto = false)}>Fechar</button>
    <button class="btn btn-primario" disabled={html === null} onclick={imprimir}>Imprimir / salvar em PDF</button>
  {/snippet}
</Modal>
