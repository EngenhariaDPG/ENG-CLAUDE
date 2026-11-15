<script lang="ts">
  // As telas do Financeiro dentro da janela do ERP: o resumo (saldo, vencidos, fluxo de caixa), a
  // receber, a pagar, as contas, as despesas fixas e o plano de contas.
  import Abas from '$lib/ui/Abas.svelte';
  import Categorias from './telas/Categorias.svelte';
  import Contas from './telas/Contas.svelte';
  import Recorrencias from './telas/Recorrencias.svelte';
  import Resumo from './telas/Resumo.svelte';
  import Titulos from './telas/Titulos.svelte';

  let aba = $state('resumo');
  const abas = [
    { id: 'resumo', rotulo: 'Resumo' }, { id: 'receber', rotulo: 'A receber' }, { id: 'pagar', rotulo: 'A pagar' },
    { id: 'contas', rotulo: 'Contas e caixa' }, { id: 'fixas', rotulo: 'Despesas fixas' }, { id: 'categorias', rotulo: 'Plano de contas' },
  ];
</script>

<div class="mx-auto max-w-6xl space-y-3 p-5">
  <div class="flex items-baseline gap-2">
    <h1 class="text-lg font-semibold">Financeiro</h1>
    <span class="text-[12px] text-texto-3">complemento</span>
  </div>
  <Abas {abas} bind:atual={aba} />
  {#if aba === 'resumo'}
    <Resumo onabrir={(a) => (aba = a)} />
  {:else if aba === 'receber' || aba === 'pagar'}
    {#key aba}<Titulos tipo={aba} />{/key}
  {:else if aba === 'contas'}
    <Contas />
  {:else if aba === 'fixas'}
    <Recorrencias />
  {:else}
    <Categorias />
  {/if}
</div>
