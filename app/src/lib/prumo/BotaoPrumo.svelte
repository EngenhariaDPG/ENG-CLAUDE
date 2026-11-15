<script lang="ts">
  // Botão do Prumo na barra superior dos programas (2.10.1): não cobre o conteúdo da tela.
  import Icone from '../ui/Icone.svelte';
  import { alternarPrumo, prumo } from './estado.svelte';
  // o nome do programa no texto de ajuda (Eng CRM ou Eng ERP)
  let { programa = 'Eng CRM' }: { programa?: string } = $props();
</script>

<button class="flex h-7 shrink-0 items-center gap-1.5 rounded-[2px] border px-2 text-[12px] font-semibold
    {prumo.aberto ? 'border-acento bg-acento-suave text-texto' : 'border-acento/50 bg-superficie text-texto-2 hover:border-acento hover:text-texto'}"
  onclick={alternarPrumo} title="Prumo, o assistente do {programa} (Ctrl+J)" aria-pressed={prumo.aberto}>
  <span class="grid h-5 w-5 place-items-center rounded-[2px] bg-acento text-[#0d1216]"><Icone nome="prumo" tamanho={13} /></span>Prumo
  <span class="kbd hidden lg:inline">Ctrl J</span>
</button>
