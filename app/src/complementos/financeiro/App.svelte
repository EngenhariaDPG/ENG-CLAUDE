<script lang="ts">
  // As telas do Financeiro dentro da janela do ERP. 1.0: o resumo (saldo, vencidos, fluxo de caixa),
  // a receber, a pagar e os cadastros (contas, despesas fixas, plano de contas). 1.1: a conciliação
  // pelo extrato OFX, a cobrança dos atrasados, os impostos (apuração e as tabelas com data de
  // início), o DRE e o pacote do contador.
  import Abas from '$lib/ui/Abas.svelte';
  import Categorias from './telas/Categorias.svelte';
  import Cobranca from './telas/Cobranca.svelte';
  import Conciliacao from './telas/Conciliacao.svelte';
  import Contador from './telas/Contador.svelte';
  import Contas from './telas/Contas.svelte';
  import Dre from './telas/Dre.svelte';
  import Impostos from './telas/Impostos.svelte';
  import Recorrencias from './telas/Recorrencias.svelte';
  import Resumo from './telas/Resumo.svelte';
  import Titulos from './telas/Titulos.svelte';

  let aba = $state('resumo');
  let cadastro = $state('contas');
  const abas = [
    { id: 'resumo', rotulo: 'Resumo' }, { id: 'receber', rotulo: 'A receber' }, { id: 'pagar', rotulo: 'A pagar' },
    { id: 'conciliacao', rotulo: 'Conciliação' }, { id: 'cobranca', rotulo: 'Cobrança' }, { id: 'impostos', rotulo: 'Impostos' },
    { id: 'dre', rotulo: 'DRE' }, { id: 'contador', rotulo: 'Contador' }, { id: 'cadastros', rotulo: 'Cadastros' },
  ];
  const cadastros = [
    { id: 'contas', rotulo: 'Contas e caixa' }, { id: 'fixas', rotulo: 'Despesas fixas' }, { id: 'categorias', rotulo: 'Plano de contas' },
  ];
  /** Abre uma aba pelo nome (as de cadastro abrem dentro de "Cadastros"). */
  function abrir(a: string) {
    if (cadastros.some((c) => c.id === a)) {
      cadastro = a;
      aba = 'cadastros';
    } else aba = a;
  }
</script>

<div class="mx-auto max-w-6xl space-y-3 p-5">
  <div class="flex items-baseline gap-2">
    <h1 class="text-lg font-semibold">Financeiro</h1>
    <span class="text-[12px] text-texto-3">complemento</span>
  </div>
  <Abas {abas} bind:atual={aba} />
  {#if aba === 'resumo'}
    <Resumo onabrir={abrir} />
  {:else if aba === 'receber' || aba === 'pagar'}
    {#key aba}<Titulos tipo={aba} />{/key}
  {:else if aba === 'conciliacao'}
    <Conciliacao onabrir={abrir} />
  {:else if aba === 'cobranca'}
    <Cobranca />
  {:else if aba === 'impostos'}
    <Impostos />
  {:else if aba === 'dre'}
    <Dre />
  {:else if aba === 'contador'}
    <Contador />
  {:else}
    <Abas abas={cadastros} bind:atual={cadastro} />
    {#if cadastro === 'contas'}<Contas />{:else if cadastro === 'fixas'}<Recorrencias />{:else}<Categorias />{/if}
  {/if}
</div>
