<script lang="ts">
  // O escopo do contrato: os serviços contratados (vêm da opção aceita do orçamento ou são escritos
  // aqui). Cada linha: o que é, o detalhe, quantidade, unidade, preço de uma unidade e se se repete
  // (o recorrente gera as OS do período na 0.5).
  import type { ItemContrato } from '../../gerado/api';
  import { moeda } from '$lib/formato';
  import { itemVazio } from './comum';

  let { itens = $bindable(), editavel }: { itens: ItemContrato[]; editavel: boolean } = $props();
</script>

<div class="overflow-x-auto">
  <table class="tabela">
    <thead><tr><th>Serviço</th><th class="w-20 text-right">Qtd.</th><th class="w-24">Unidade</th><th class="w-32 text-right">Preço un.</th><th class="w-20 text-center">Repete</th>{#if editavel}<th class="w-8"></th>{/if}</tr></thead>
    <tbody>
      {#each itens as it, i (i)}
        <tr>
          <td>
            {#if editavel}
              <input class="input" bind:value={it.descricao} placeholder="O que é" aria-label="Serviço" />
              <textarea class="input mt-1 text-[12px]" rows="1" value={it.detalhe ?? ''} oninput={(e) => (it.detalhe = e.currentTarget.value || null)} placeholder="Detalhe do escopo (opcional)" aria-label="Detalhe"></textarea>
            {:else}
              <div class="font-medium">{it.descricao}{it.exige_art ? ' · ART' : ''}</div>
              {#if it.detalhe}<div class="text-[12px] whitespace-pre-line text-texto-2">{it.detalhe}</div>{/if}
            {/if}
          </td>
          <td class="text-right">{#if editavel}<input class="input num" inputmode="decimal" bind:value={it.quantidade} aria-label="Quantidade" />{:else}<span class="num">{it.quantidade}</span>{/if}</td>
          <td>{#if editavel}<input class="input" value={it.unidade ?? ''} oninput={(e) => (it.unidade = e.currentTarget.value || null)} aria-label="Unidade" />{:else}{it.unidade ?? ''}{/if}</td>
          <td class="text-right">{#if editavel}<input class="input num" inputmode="decimal" value={it.preco_unitario ?? ''} oninput={(e) => (it.preco_unitario = e.currentTarget.value || null)} aria-label="Preço" />{:else}<span class="num">{moeda(it.preco_unitario)}</span>{/if}</td>
          <td class="text-center"><input type="checkbox" bind:checked={it.recorrente} disabled={!editavel} aria-label="Repete" /></td>
          {#if editavel}<td><button type="button" class="btn btn-fantasma btn-sm" title="Tirar" onclick={() => itens.splice(i, 1)}>×</button></td>{/if}
        </tr>
      {:else}
        <tr><td colspan="6" class="py-4 text-center text-[13px] text-texto-3">Nenhum serviço no escopo.</td></tr>
      {/each}
    </tbody>
  </table>
</div>
{#if editavel}<div class="px-3 py-2"><button type="button" class="btn btn-sm" onclick={() => itens.push(itemVazio())}>+ Serviço</button></div>{/if}
