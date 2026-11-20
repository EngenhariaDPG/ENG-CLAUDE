<script lang="ts">
  // As telas do Financeiro dentro da janela do ERP. 1.0: o resumo (saldo, vencidos, fluxo de caixa),
  // a receber, a pagar e os cadastros. 1.1: a conciliação pelo extrato OFX, a cobrança dos atrasados,
  // os impostos, o DRE e o pacote do contador. 1.4 (F3-R11 e F3-R12, docs/acabamento/fase-3.md): seis
  // abas — Relatórios junta Impostos, DRE e Contador; as despesas fixas entram em A pagar; as contas e
  // o plano de contas vão para as Configurações do ERP 1.5 (`pagina = 'cadastros'`), e a aba Cadastros
  // só fica com o ERP antigo.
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
  import { abasDoFinanceiro, DENTRO, destinoDe } from './comum';
  import { contexto } from './contexto';

  let { pagina }: { pagina?: 'cadastros' } = $props();

  const configuracoes = !!contexto().configuracoes;
  const abas = abasDoFinanceiro(configuracoes);
  let aba = $state('resumo');
  // a aba de dentro de cada aba que tem abas (A pagar, Relatórios, Cadastros)
  let dentro = $state<Record<string, string>>({ pagar: 'titulos', relatorios: 'impostos', cadastros: 'contas' });

  /** Abre uma tela pelo nome; as contas e o plano de contas, com o ERP 1.5, abrem nas Configurações dele. */
  function abrir(nome: string) {
    const d = destinoDe(nome, configuracoes);
    if (!d) return contexto().ir(`/config?secao=financeiro`);
    aba = d[0];
    if (d[1]) dentro[d[0]] = d[1];
  }
</script>

{#if pagina === 'cadastros'}
  <!-- nas Configurações do ERP: só as contas e o plano de contas -->
  <div class="space-y-3">
    <Abas abas={DENTRO.cadastros} bind:atual={dentro.cadastros} />
    {#if dentro.cadastros === 'contas'}<Contas />{:else}<Categorias />{/if}
  </div>
{:else}
  <div class="w-full space-y-3 px-6 py-5">
    <div class="flex items-baseline gap-2">
      <h1 class="text-lg font-semibold">Financeiro</h1>
      <span class="text-[12px] text-texto-3">complemento</span>
    </div>
    <Abas {abas} bind:atual={aba} />
    {#if aba === 'resumo'}
      <Resumo onabrir={abrir} />
    {:else if aba === 'receber'}
      <Titulos tipo="receber" />
    {:else if aba === 'pagar'}
      <Abas abas={DENTRO.pagar} bind:atual={dentro.pagar} />
      {#if dentro.pagar === 'fixas'}<Recorrencias />{:else}{#key aba}<Titulos tipo="pagar" />{/key}{/if}
    {:else if aba === 'conciliacao'}
      <Conciliacao onabrir={abrir} />
    {:else if aba === 'cobranca'}
      <Cobranca />
    {:else if aba === 'relatorios'}
      <Abas abas={DENTRO.relatorios} bind:atual={dentro.relatorios} />
      {#if dentro.relatorios === 'impostos'}<Impostos />{:else if dentro.relatorios === 'dre'}<Dre />{:else}<Contador />{/if}
    {:else}
      <Abas abas={DENTRO.cadastros} bind:atual={dentro.cadastros} />
      {#if dentro.cadastros === 'contas'}<Contas />{:else}<Categorias />{/if}
    {/if}
  </div>
{/if}
