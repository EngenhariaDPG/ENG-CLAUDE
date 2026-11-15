<script lang="ts">
  // A apuração de um mês: a receita (pela competência ou pelo caixa, como o regime diz), a receita de
  // 12 meses e o fator R no Simples, cada imposto com a memória do cálculo e o vencimento, e o que os
  // clientes retiveram nas notas. "Lançar a pagar" cria (ou acerta) uma conta a pagar por imposto;
  // rodar de novo não duplica. É uma estimativa pelas tabelas cadastradas: o contador confere.
  import type { Apuracao } from '../../gerado/api';
  import { data as dataBr, mesExtenso, moeda } from '$lib/formato';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { diaUm, mesPassado, percentual } from '../../comum';
  import { chamar, contexto, executar } from '../../contexto';

  let { onregime }: { onregime: () => void } = $props();

  let mes = $state(mesPassado());
  let a = $state<Apuracao | null>(null);
  const NOMES: Record<string, string> = { iss: 'ISS', inss: 'INSS', irrf: 'IR', pcc: 'PIS/COFINS/CSLL', outras: 'Sem detalhe' };

  $effect(() => {
    const m = mes;
    a = null;
    chamar('fin_apuracao', { mes: diaUm(m) })
      .then((r) => (a = r))
      .catch((e) => contexto().tratarErro(e));
  });
  async function lancar() {
    const r = await executar('fin_impostos_lancar', { mes: diaUm(mes) });
    if (!r) return;
    a = r.apuracao;
    contexto().ok(r.criados || r.atualizados ? `${r.criados} conta(s) a pagar nova(s), ${r.atualizados} acertada(s)` : 'Já estava lançado');
  }
</script>

<div class="flex flex-wrap items-end gap-3">
  <label class="flex flex-col gap-1 text-[12px] text-texto-2">Mês<input class="input w-44" type="month" bind:value={mes} /></label>
  {#if a?.impostos.length}<button class="btn btn-primario" onclick={lancar}>Lançar como contas a pagar</button>{/if}
</div>
{#if !a}
  <Carregando />
{:else}
  {#each a.avisos as aviso (aviso)}
    <div class="rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-[13px] text-alerta">
      {aviso}{#if !a.regime} <button class="link ml-1" onclick={onregime}>Cadastrar o regime</button>{/if}
    </div>
  {/each}
  {#if a.regime}
    <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
      <div class="card px-4 py-3"><div class="rotulo">Regime</div><div class="font-semibold">{a.regime === 'simples' ? `Simples · Anexo ${a.anexo ?? '—'}` : 'Lucro presumido'}</div><div class="text-[11px] text-texto-3">pela {a.apuracao === 'caixa' ? 'data do recebimento' : 'competência da nota'}</div></div>
      <div class="card px-4 py-3"><div class="rotulo">Receita de {mesExtenso(mes)}</div><div class="num text-lg font-semibold">{moeda(a.receita_mes)}</div></div>
      <div class="card px-4 py-3"><div class="rotulo">Receita de 12 meses</div><div class="num text-lg font-semibold">{a.rbt12 !== null ? moeda(a.rbt12) : '—'}</div>{#if a.fator_r !== null}<div class="text-[11px] text-texto-3">fator R {percentual(a.fator_r)}</div>{/if}</div>
      <div class="card px-4 py-3"><div class="rotulo">Impostos estimados</div><div class="num text-lg font-semibold">{moeda(a.total)}</div></div>
    </div>
    <section class="card">
      <table class="tabela">
        <thead><tr><th>Imposto</th><th class="text-right">Base</th><th class="text-right">Alíquota</th><th class="text-right">Valor</th><th>Vence</th></tr></thead>
        <tbody>
          {#each a.impostos as i (i.codigo)}
            <tr>
              <td><div class="font-medium">{i.nome}</div><div class="text-[11px] text-texto-3">{i.memoria}</div></td>
              <td class="num text-right">{moeda(i.base)}</td>
              <td class="num text-right">{percentual(i.aliquota)}</td>
              <td class="num text-right font-medium">{moeda(i.valor)}</td>
              <td class="text-[12px] whitespace-nowrap">{dataBr(i.vencimento)}</td>
            </tr>
          {:else}
            <tr><td colspan="5" class="py-4 text-center text-[13px] text-texto-3">Nenhum imposto no mês.</td></tr>
          {/each}
        </tbody>
      </table>
    </section>
    {#if Number(a.retido) > 0}
      <section class="card px-4 py-3 text-[13px]">
        <div class="rotulo">Retido pelos clientes nas notas do mês: {moeda(a.retido)}</div>
        <div class="mt-1 flex flex-wrap gap-4">{#each Object.entries(a.retido_detalhe) as [k, v] (k)}<span>{NOMES[k] ?? k}: <b class="num">{moeda(v)}</b></span>{/each}</div>
        <p class="mt-1 text-[11px] text-texto-3">O que foi retido costuma ser compensado nos impostos do mês: confira com o contador.</p>
      </section>
    {/if}
    <p class="text-[11px] text-texto-3">Estimativa pelas tabelas cadastradas em Regime, Tributos e Faixas. Lei nova: cadastre a linha nova com a data em que passa a valer.</p>
  {/if}
{/if}
