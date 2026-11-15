<script lang="ts">
  import Modal from './Modal.svelte';
  let { aberto = $bindable(false), titulo, texto, rotulo = 'Confirmar', perigo = false, onconfirmar }:
    { aberto?: boolean; titulo: string; texto: string; rotulo?: string; perigo?: boolean; onconfirmar: () => void } = $props();
  const ok = () => { aberto = false; onconfirmar(); };
</script>

<Modal bind:aberto {titulo} largura="max-w-sm" onenviar={ok}>
  <p class="text-[13px] leading-relaxed text-texto-2">{texto}</p>
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn {perigo ? 'btn-perigo' : 'btn-primario'}" onclick={ok}>{rotulo}</button>
  {/snippet}
</Modal>
