<script lang="ts">
  import type { MotivoPerda } from '$lib/tipos';
  import Modal from '$lib/ui/Modal.svelte';
  import { MOTIVOS_PERDA } from '$lib/formato';

  let { aberto = $bindable(false), titulo = 'Marcar como perdida', onconfirmar }:
    { aberto?: boolean; titulo?: string; onconfirmar: (motivo: MotivoPerda) => void } = $props();
  let motivo = $state<MotivoPerda>('preco');
</script>

<Modal bind:aberto {titulo} largura="max-w-sm" onenviar={() => { aberto = false; onconfirmar(motivo); }}>
  <p class="mb-3 text-[13px] text-texto-2">O motivo alimenta o relatório de perdas.</p>
  <div class="flex flex-col gap-1.5">
    {#each Object.entries(MOTIVOS_PERDA) as [k, v] (k)}
      <label class="flex items-center gap-2 rounded-[2px] border border-borda px-3 py-2 text-[13px] {motivo === k ? 'border-acento bg-acento-suave' : ''}">
        <input type="radio" name="motivo" value={k} bind:group={motivo} /> {v}
      </label>
    {/each}
  </div>
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-perigo" onclick={() => { aberto = false; onconfirmar(motivo); }}>Confirmar perda</button>
  {/snippet}
</Modal>
