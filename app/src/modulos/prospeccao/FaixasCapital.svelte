<script lang="ts">
  // As faixas de capital social (fase 25, F25-R02), em Configurações › Campanhas e busca: o nome e o limite de cada
  // faixa; a última não tem limite. A campanha nova e a lista da base mostram as faixas no filtro de capital.
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { novaFaixa, numeroDigitado } from '$lib/faixas';
  import { inteiro } from '$lib/formato';
  import type { Faixa } from '$lib/tipos';

  let faixas = $state<Faixa[]>([]);
  onMount(() => {
    chamar('campanha_faixas_capital').then((l) => (faixas = l)).catch(tratarErro);
  });
  async function salvar() {
    const r = await executar('campanha_faixas_capital_salvar', { faixas }, 'Faixas de capital salvas');
    if (r) faixas = r;
  }
</script>

<section class="card space-y-2 p-4" data-faixas-capital>
  <div class="t-cartao font-semibold">Faixas de capital social</div>
  <p class="t-legenda text-texto-2">Aparecem no filtro de capital social da campanha nova e da Base da Receita. A última faixa não tem limite.</p>
  {#each faixas as f, i (i)}
    <div class="flex flex-wrap items-center gap-2 t-legenda">
      <input class="input w-44" maxlength="30" bind:value={f.nome} aria-label="Nome da faixa {i + 1}" />
      {#if i < faixas.length - 1}
        até R$ <input class="input w-36" inputmode="decimal" aria-label="Até quantos reais (faixa {i + 1})" value={f.ate ?? ''}
          onchange={(e) => (f.ate = numeroDigitado(e.currentTarget.value))} />
      {:else}
        <span class="text-texto-3">acima de R$ {inteiro(faixas[i - 1]?.ate ?? 0)}</span>
      {/if}
      {#if faixas.length > 1}<button type="button" class="btn btn-sm btn-fantasma" onclick={() => (faixas = faixas.filter((_, k) => k !== i))}>Tirar</button>{/if}
    </div>
  {/each}
  <div class="flex gap-2">
    {#if faixas.length < 8}<button type="button" class="btn btn-sm" onclick={() => (faixas = novaFaixa(faixas, 100000) as Faixa[])}>Adicionar faixa</button>{/if}
    <button type="button" class="btn btn-sm ml-auto" onclick={salvar} data-salvar-faixas-capital>Salvar as faixas</button>
  </div>
</section>
