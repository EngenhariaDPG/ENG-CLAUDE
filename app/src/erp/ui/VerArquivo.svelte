<script lang="ts">
  // Um arquivo do cofre dentro do ERP: o PDF no visualizador da janela, a foto inteira. O endereço é
  // temporário (`blob:`) e é liberado ao fechar. O resto (DWG, planilhas) abre no programa do computador.
  import type { RevisaoDocumento } from '../gerado/api';
  import Modal from '$lib/ui/Modal.svelte';
  import { abrir, endereco } from '../telas/documentos/comum';
  import { noDesktop } from '../api';

  let { revisao = $bindable(null) }: { revisao: RevisaoDocumento | null } = $props();
  let vendo = $state<{ nome: string; url: string; tipo: string } | null>(null);

  $effect(() => {
    const r = revisao;
    if (!r) return;
    let cancelado = false;
    endereco(r).then((e) => {
      if (cancelado && e) URL.revokeObjectURL(e.url);
      else vendo = e;
    });
    return () => {
      cancelado = true;
      if (vendo) URL.revokeObjectURL(vendo.url);
      vendo = null;
    };
  });
</script>

<Modal bind:aberto={() => revisao !== null, (v) => { if (!v) revisao = null; }} titulo={revisao ? `${revisao.nome_arquivo} (rev. ${revisao.revisao})` : ''} largura="max-w-5xl">
  {#if vendo}
    {#if vendo.tipo.startsWith('image/')}
      <img src={vendo.url} alt={vendo.nome} class="mx-auto max-h-[70vh]" />
    {:else}
      <iframe src={vendo.url} title={vendo.nome} class="h-[70vh] w-full rounded-[2px] border border-borda bg-white"></iframe>
    {/if}
  {/if}
  {#snippet rodape()}
    {#if revisao}<button class="btn" onclick={() => revisao && abrir(revisao)}>{noDesktop ? 'Abrir no programa do computador' : 'Baixar'}</button>{/if}
    <button class="btn btn-primario" onclick={() => (revisao = null)}>Fechar</button>
  {/snippet}
</Modal>
