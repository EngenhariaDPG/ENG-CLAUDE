<script lang="ts">
  // A carteira de uma empresa (aba da ficha): o que ela comprou, entrega, vencimento e o que
  // oferecer a mais. As ações ficam na tela Carteira.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '$lib/api';
  import { data, moeda, relativo } from '$lib/formato';
  import type { ItemCarteira, OfertaRelacionada } from '$lib/tipos';
  import Carregando from '$lib/ui/Carregando.svelte';

  let { empresaId }: { empresaId: number } = $props();
  let itens = $state<ItemCarteira[] | null>(null);
  let ofertas = $state<OfertaRelacionada[]>([]);
  const SIT: Record<string, string> = { a_entregar: 'a entregar', entregue: 'entregue', renovacao: 'em renovação', renovado: 'renovado', nao_renova: 'não renova' };

  onMount(async () => {
    try {
      [itens, ofertas] = await Promise.all([
        chamar('carteira_listar', { filtro: { empresa_id: empresaId } }),
        chamar('carteira_ofertas', { empresa_id: empresaId }),
      ]);
    } catch (e) {
      tratarErro(e);
    }
  });
</script>

{#if !itens}
  <Carregando />
{:else}
  <table class="tabela">
    <thead><tr><th>O que comprou</th><th>Entregue</th><th>Vence</th><th>Situação</th><th class="num">Valor</th></tr></thead>
    <tbody>
      {#each itens as i (i.id)}
        <tr>
          <td><div>{i.descricao}</div><div class="text-[11px] text-texto-3">venda <a class="link" href="#/oportunidades/{i.oportunidade_id}">{i.oportunidade_codigo}</a>{i.avaliacao !== null ? ` · nota ${i.avaliacao}` : ''}</div></td>
          <td class="text-[12px]">{i.entregue_em ? data(i.entregue_em) : '—'}</td>
          <td class="text-[12px]">{i.vence_em ? `${data(i.vence_em)} (${relativo(i.vence_em)})` : '—'}</td>
          <td class="text-[12px]">{SIT[i.situacao] ?? i.situacao}{#if i.renovacao_id} · <a class="link" href="#/oportunidades/{i.renovacao_id}">{i.renovacao_codigo}</a>{/if}</td>
          <td class="num">{moeda(i.valor)}</td>
        </tr>
      {:else}
        <tr><td colspan="5" class="py-6 text-center text-texto-3">Nada vendido ainda. Venda ganha entra aqui sozinha.</td></tr>
      {/each}
    </tbody>
  </table>
  {#if ofertas.length}
    <p class="border-t border-borda px-3 py-2 text-[12px] text-texto-2">Para oferecer: {ofertas.map((o) => `${o.servico_nome} (comprou ${o.porque})`).join('; ')}. <a class="link" href="#/carteira">Abrir a Carteira</a></p>
  {/if}
{/if}
