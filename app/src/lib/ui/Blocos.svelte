<script lang="ts" module>
  /** Um bloco da tela Hoje (fase 19, F19-R01 e F19-R02). */
  export interface Bloco {
    /** o ícone próprio (`icones-app.json`) */
    iconeApp: string;
    nome: string;
    /** a tela que o bloco abre */
    caminho: string;
    /** o número que pede ação ("3"), se houver */
    numero?: string | null;
    /** o texto depois do número ("vencem esta semana") ou a linha sem número */
    texto?: string | null;
    /** alerta: a borda em destaque; perigo: também o ponto vermelho (algo vencido) */
    tom?: 'normal' | 'alerta' | 'perigo';
  }
</script>

<script lang="ts">
  // Os blocos da tela Hoje no ERP e no CRM (fase 19): um bloco por área, com o ícone próprio, o nome e a linha de
  // informação. O bloco só mostra número quando ele pede ação (a lição das Live Tiles: informação sem ação é
  // enfeite). A borda em destaque é o "precisa de você"; o ponto vermelho, o que já venceu.
  import IconeApp from './IconeApp.svelte';
  import { ir } from '$lib/rota.svelte';

  let { blocos }: { blocos: Bloco[] } = $props();
</script>

<nav class="grid grid-cols-[repeat(auto-fill,minmax(190px,1fr))] gap-3" aria-label="Áreas" data-blocos>
  {#each blocos as b (b.caminho)}
    <button type="button" onclick={() => ir(b.caminho)} data-bloco={b.caminho}
      class="relative flex min-h-[124px] flex-col items-start gap-2 rounded-[10px] border bg-superficie p-4 text-left transition-colors hover:border-borda-forte focus-visible:outline-2 focus-visible:outline-acento
        {b.tom === 'alerta' || b.tom === 'perigo' ? 'border-alerta' : 'border-borda'}">
      {#if b.tom === 'perigo'}<span class="absolute right-3 top-3 h-2.5 w-2.5 rounded-full bg-perigo" title="Há algo vencido" data-vencido></span>{/if}
      <IconeApp nome={b.iconeApp} tamanho={48} />
      <!-- o nome e a informação em linhas próprias (o bloco tem várias linhas de propósito) -->
      <div class="font-semibold">{b.nome}</div>
      {#if b.numero || b.texto}
        <div class="t-legenda text-texto-2" data-info>
          {#if b.numero}<b class="mr-1 font-mono t-pagina tabular-nums {b.tom === 'alerta' || b.tom === 'perigo' ? 'text-alerta' : 'text-texto'}">{b.numero}</b>{/if}{b.texto ?? ''}
        </div>
      {/if}
    </button>
  {/each}
</nav>
