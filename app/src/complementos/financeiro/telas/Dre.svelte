<script lang="ts">
  // O DRE gerencial do mês, com o acumulado do ano, pelas linhas do plano de contas: receita, impostos,
  // custo dos serviços, despesas, o resultado e o que sobra depois de investimentos e retiradas. Pela
  // competência (o mês das notas) ou pelo caixa (o mês em que o dinheiro entrou e saiu).
  import type { Dre } from '../gerado/api';
  import { mesAtual, mesExtenso, moeda } from '$lib/formato';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { diaUm } from '../comum';
  import { chamar, contexto } from '../contexto';

  let mes = $state(mesAtual());
  let base = $state('competencia');
  let dre = $state<Dre | null>(null);
  $effect(() => {
    const [m, b] = [mes, base];
    dre = null;
    chamar('fin_dre', { mes: diaUm(m), base: b })
      .then((r) => (dre = r))
      .catch((e) => contexto().tratarErro(e));
  });
  const estilo = (nivel: number) => (nivel === 0 ? 'bg-superficie-2 font-semibold' : nivel === 1 ? 'font-medium' : 'text-[12px] text-texto-2');
</script>

<div class="flex flex-wrap items-end gap-3">
  <label class="flex flex-col gap-1 text-[12px] text-texto-2">Mês<input class="input w-44" type="month" bind:value={mes} /></label>
  <label class="flex flex-col gap-1 text-[12px] text-texto-2">Pela
    <select class="input w-44" bind:value={base}><option value="competencia">competência</option><option value="caixa">caixa</option></select>
  </label>
</div>
<section class="card">
  {#if !dre}
    <Carregando />
  {:else}
    <table class="tabela">
      <thead><tr><th></th><th class="text-right">{mesExtenso(mes).replace(/^./, (c) => c.toUpperCase())}</th><th class="text-right">No ano</th></tr></thead>
      <tbody>
        {#each dre.linhas as l, i (i)}
          <tr class={estilo(l.nivel)}>
            <td class={l.nivel === 2 ? 'pl-8' : ''}>{l.rotulo}</td>
            <td class="num text-right {l.nivel === 0 && Number(l.mes) < 0 ? 'text-perigo' : ''}">{moeda(l.mes)}</td>
            <td class="num text-right {l.nivel === 0 && Number(l.ano) < 0 ? 'text-perigo' : ''}">{moeda(l.ano)}</td>
          </tr>
        {/each}
      </tbody>
    </table>
    <p class="px-4 py-2 text-[11px] text-texto-3">
      {base === 'caixa' ? 'Pelo caixa: o que foi recebido e pago no mês; juros e multas recebidos entram em outras receitas, os pagos em despesas financeiras.' : 'Pela competência: o valor das notas e contas do mês, pagas ou não (as canceladas ficam de fora).'}
      As linhas vêm do plano de contas (Cadastros).
    </p>
  {/if}
</section>
