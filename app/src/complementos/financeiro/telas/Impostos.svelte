<script lang="ts">
  // Os impostos: a apuração do mês (e o lançamento como contas a pagar) e as tabelas fiscais. As
  // regras são dados com data de início — o regime da empresa, os tributos, as retenções e as faixas
  // do Simples. Quando a lei muda, cadastra-se a linha nova a partir do dia em que ela vale; a antiga
  // continua valendo para trás. Nenhuma atualização de programa é preciso.
  import { onMount } from 'svelte';
  import type { TabelasFiscais } from '../gerado/api';
  import Abas from '$lib/ui/Abas.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { chamar, contexto } from '../contexto';
  import Apuracao from './impostos/Apuracao.svelte';
  import Faixas from './impostos/Faixas.svelte';
  import ReceitaAnterior from './impostos/ReceitaAnterior.svelte';
  import Regimes from './impostos/Regimes.svelte';
  import Tabelas from './impostos/Tabelas.svelte';

  let aba = $state('apuracao');
  let tabelas = $state<TabelasFiscais | null>(null);
  const abas = [
    { id: 'apuracao', rotulo: 'Apuração do mês' }, { id: 'regime', rotulo: 'Regime' }, { id: 'tabelas', rotulo: 'Tributos e retenções' },
    { id: 'faixas', rotulo: 'Faixas do Simples' }, { id: 'anterior', rotulo: 'Receita anterior' },
  ];
  onMount(async () => {
    try {
      tabelas = await chamar('fin_fiscal_tabelas');
      if (!tabelas.regimes.length) aba = 'regime';
    } catch (e) {
      contexto().tratarErro(e);
    }
  });
</script>

<Abas {abas} bind:atual={aba} />
{#if !tabelas}
  <Carregando />
{:else if aba === 'apuracao'}
  <Apuracao onregime={() => (aba = 'regime')} />
{:else if aba === 'regime'}
  <Regimes bind:tabelas />
{:else if aba === 'tabelas'}
  <Tabelas bind:tabelas />
{:else if aba === 'faixas'}
  <Faixas bind:tabelas />
{:else}
  <ReceitaAnterior bind:tabelas />
{/if}
