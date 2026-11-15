<script lang="ts">
  // As contas do contrato, ao lado da tela: o total previsto, o líquido depois das retenções, o que
  // já venceu (a cobrar) e o que vem; e, só para você, o custo orçado e o que sobra. No rascunho,
  // avisa quando o total não bate com o valor aceito no orçamento (depois de ativo, aditivos e
  // renovações mudam o total de propósito).
  import type { DadosContrato, TotaisContrato } from '../../gerado/api';
  import { moeda } from '$lib/formato';

  let { totais, dados, rascunho }: { totais: TotaisContrato | null; dados: DadosContrato; rascunho: boolean } = $props();

  const total = $derived(Number(totais?.total ?? 0));
  const aceite = $derived(totais?.valor_aceite ? Number(totais.valor_aceite) : null);
  const custo = $derived(dados.custo_previsto ? Number(dados.custo_previsto) : null);
  const temRetencao = $derived(totais && totais.liquido !== totais.total);
</script>

<section class="card p-4 text-[13px]">
  <div class="rotulo mb-2">Valores previstos</div>
  {#if !totais}
    <p class="text-texto-3">Preencha o pagamento.</p>
  {:else}
    <div class="flex justify-between"><span>Total</span><b class="num">{moeda(totais.total)}</b></div>
    {#if temRetencao}<div class="flex justify-between text-texto-2"><span>Líquido (após retenções)</span><span class="num">{moeda(totais.liquido)}</span></div>{/if}
    {#if Number(totais.vencido) > 0}<div class="flex justify-between text-alerta"><span>Já venceu (a cobrar)</span><span class="num">{moeda(totais.vencido)}</span></div>{/if}
    <div class="flex justify-between text-texto-2"><span>A vencer</span><span class="num">{moeda(totais.a_vencer)}</span></div>
    {#if rascunho && aceite !== null && Math.abs(aceite - total) >= 0.01}
      <p class="mt-2 rounded-[2px] bg-alerta-suave px-2 py-1 text-[12px] text-alerta">O aceite do orçamento foi {moeda(aceite)}; o contrato soma {moeda(total)}.</p>
    {/if}
  {/if}
</section>
{#if custo !== null}
  <section class="card p-4 text-[13px]">
    <div class="rotulo mb-2">Só para você</div>
    <div class="flex justify-between text-texto-2"><span>Custo orçado</span><span class="num">{moeda(custo)}</span></div>
    {#if dados.tipo === 'avulso'}<div class="flex justify-between"><span>Sobra antes dos impostos</span><span class="num">{moeda(total - custo)}</span></div>{/if}
    <p class="mt-1 text-[11px] text-texto-3">O resultado de verdade (o que entrou menos o que saiu) vem com o Financeiro.</p>
  </section>
{/if}
