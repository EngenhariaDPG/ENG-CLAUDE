<script lang="ts">
  // As abas de um conjunto de telas irmãs (2.42, ADR 0049): Hoje · Agenda, Lista · Mapa, Campanhas ·
  // Personas · Setores. Cada aba é um link para a tela dela (o caminho não muda), com o mesmo visual
  // das abas de dentro das telas (`Abas.svelte`). O App desenha esta faixa acima da tela.
  type Aba = { caminho: string; rotulo: string };
  let { abas, atual }: { abas: Aba[]; atual: string } = $props();
</script>

<nav class="flex gap-1 overflow-x-auto border-b border-borda px-6 pt-2" aria-label="Telas desta seção">
  {#each abas as a (a.caminho)}
    <a href={'#' + a.caminho} aria-current={atual === a.caminho ? 'page' : undefined}
      class="-mb-px shrink-0 border-b-2 px-3 py-2 text-[13px] font-medium whitespace-nowrap transition-colors
        {atual === a.caminho ? 'border-acento text-texto' : 'border-transparent text-texto-2 hover:text-texto'}">
      {a.rotulo}
    </a>
  {/each}
</nav>
