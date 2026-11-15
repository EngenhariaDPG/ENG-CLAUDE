<script lang="ts">
  // Como o cliente paga. Recorrente: o valor de cada período, o período, o dia e o mês do vencimento.
  // Nos dois tipos, as parcelas combinadas à parte: o pagamento inteiro do avulso ("entrada" e "na
  // entrega") ou as cobranças únicas do recorrente ("implantação"). "Dividir" monta parcelas iguais.
  import type { DadosContrato } from '../../gerado/api';
  import { hojeISO, moeda } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import { PERIODOS, dividir, parcelaVazia } from './comum';

  let { d = $bindable(), editavel, erro }: { d: DadosContrato; editavel: boolean; erro?: string } = $props();

  let vezes = $state(2);
  let primeiro = $state(hojeISO());
  const somaParcelas = $derived(d.parcelas_avulsas.reduce((s, p) => s + Number(p.valor || 0), 0));

  /** Troca as parcelas por `vezes` parcelas iguais do total de agora (ou do total do escopo). */
  function dividirTotal() {
    const escopo = d.itens.reduce((s, i) => s + Number(i.quantidade || 0) * Number(i.preco_unitario || 0), 0);
    const total = somaParcelas || escopo;
    if (total > 0 && vezes > 0) d.parcelas_avulsas = dividir(total, vezes, primeiro || null);
  }
</script>

{#if d.tipo === 'recorrente'}
  <div class="grid grid-cols-2 gap-3 p-4 sm:grid-cols-4">
    <Campo rotulo="Valor de cada período" obrigatorio erro={erro === 'valor_periodo' ? 'Informe o valor' : undefined}>
      <input class="input num" inputmode="decimal" disabled={!editavel} value={d.valor_periodo ?? ''} oninput={(e) => (d.valor_periodo = e.currentTarget.value || null)} />
    </Campo>
    <Campo rotulo="Período">
      <select class="input" disabled={!editavel} bind:value={d.periodicidade_meses}>{#each PERIODOS as [m, r] (m)}<option value={m}>{r}</option>{/each}</select>
    </Campo>
    <Campo rotulo="Dia do vencimento" erro={erro === 'dia_vencimento' ? 'De 1 a 31' : undefined}>
      <input class="input" type="number" min="1" max="31" disabled={!editavel} bind:value={d.dia_vencimento} />
    </Campo>
    <Campo rotulo="Vence" dica="Em relação ao mês do serviço">
      <select class="input" disabled={!editavel} value={d.vence_mes_seguinte ? 's' : 'n'} onchange={(e) => (d.vence_mes_seguinte = e.currentTarget.value === 's')}>
        <option value="s">no mês seguinte</option>
        <option value="n">no mesmo mês</option>
      </select>
    </Campo>
  </div>
{/if}

<div class="border-t border-borda px-4 pt-3 pb-1 text-[12px] font-medium text-texto-2">
  {d.tipo === 'avulso' ? 'Parcelas (como o cliente paga)' : 'Cobranças únicas (implantação, levantamento…) — opcional'}
</div>
<div class="overflow-x-auto">
  <table class="tabela">
    <thead><tr><th>Parcela</th><th class="w-40">Vencimento</th><th class="w-36 text-right">Valor</th>{#if editavel}<th class="w-8"></th>{/if}</tr></thead>
    <tbody>
      {#each d.parcelas_avulsas as p, i (i)}
        <tr>
          <td>{#if editavel}<input class="input" bind:value={p.descricao} placeholder="Entrada, Na entrega…" aria-label="Parcela" />{:else}{p.descricao}{/if}</td>
          <td>{#if editavel}<input class="input" type="date" value={p.vencimento ?? ''} onchange={(e) => (p.vencimento = e.currentTarget.value || null)} aria-label="Vencimento" />{:else}{p.vencimento ?? 'sem data'}{/if}</td>
          <td class="text-right">{#if editavel}<input class="input num" inputmode="decimal" bind:value={p.valor} aria-label="Valor" />{:else}<span class="num">{moeda(p.valor)}</span>{/if}</td>
          {#if editavel}<td><button type="button" class="btn btn-fantasma btn-sm" title="Tirar" onclick={() => d.parcelas_avulsas.splice(i, 1)}>×</button></td>{/if}
        </tr>
      {/each}
    </tbody>
    {#if d.parcelas_avulsas.length}
      <tfoot><tr><td colspan="2" class="text-right text-[12px] text-texto-2">Soma</td><td class="num text-right font-medium">{moeda(somaParcelas)}</td>{#if editavel}<td></td>{/if}</tr></tfoot>
    {/if}
  </table>
</div>
{#if erro === 'parcelas_avulsas'}<p class="px-4 text-[12px] text-perigo">Confira as parcelas: cada uma com o que é e um valor.</p>{/if}
{#if editavel}
  <div class="flex flex-wrap items-center gap-2 px-4 py-2 text-[12px]">
    <button type="button" class="btn btn-sm" onclick={() => d.parcelas_avulsas.push(parcelaVazia())}>+ Parcela</button>
    <span class="ml-auto text-texto-2">Dividir o total em</span>
    <input class="input w-16" type="number" min="1" max="60" bind:value={vezes} aria-label="Quantas parcelas" />
    <span class="text-texto-2">mensais a partir de</span>
    <input class="input w-40" type="date" bind:value={primeiro} aria-label="Primeiro vencimento" />
    <button type="button" class="btn btn-sm" onclick={dividirTotal}>Dividir</button>
  </div>
{/if}
