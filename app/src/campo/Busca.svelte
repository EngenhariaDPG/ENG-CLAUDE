<script lang="ts">
  // O campo de busca das listas do Eng Campo (fase 15): filtra enquanto o Denys digita; o "×" limpa.
  let { valor = $bindable(''), dica }: { valor?: string; dica: string } = $props();
</script>

<div class="relative" data-busca>
  <input class="input min-h-11 w-full pr-10" type="search" bind:value={valor} placeholder={dica} aria-label={dica} />
  {#if valor}
    <button class="absolute top-0 right-0 flex h-11 w-10 items-center justify-center text-texto-3" aria-label="Limpar a busca" onclick={() => (valor = '')}>×</button>
  {/if}
</div>
