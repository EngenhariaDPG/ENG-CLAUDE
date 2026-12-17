<script lang="ts">
  // Os filtros comuns à lista e ao mapa: o tamanho (m²: uma faixa da configuração ou "Escolher os m²", acima de /
  // até), pessoa jurídica ou física (a obra com CNPJ ou sem) e, só na lista, a ordem.
  import { app } from './estado.svelte';
  import { ORDENS, rotuloDaFaixa } from './obras';

  let { comOrdem = false }: { comOrdem?: boolean } = $props();

  /** O valor do seletor: "todos", "livre" ou o número da faixa. */
  const valor = $derived(app.tamanho.modo === 'faixa' ? String(app.tamanho.faixa) : app.tamanho.modo);

  function escolher(v: string) {
    if (v === 'todos') app.tamanho = { modo: 'todos' };
    else if (v === 'livre') app.tamanho = { modo: 'livre', acima_de: null, ate: null };
    else app.tamanho = { modo: 'faixa', faixa: Number(v) };
  }

  /** Um limite digitado (vazio = sem limite). */
  function limite(campo: 'acima_de' | 'ate', texto: string) {
    if (app.tamanho.modo !== 'livre') return;
    const n = Number(texto.replace(/\./g, '').replace(',', '.'));
    app.tamanho = { ...app.tamanho, [campo]: texto.trim() === '' || !Number.isFinite(n) ? null : n };
  }
</script>

<select class="input w-64" aria-label="Tamanho da obra (m²)" value={valor} onchange={(e) => escolher(e.currentTarget.value)} data-tamanho>
  <option value="todos">Todos os tamanhos</option>
  {#each app.faixas as _, i (i)}<option value={String(i)}>{rotuloDaFaixa(app.faixas, i)}</option>{/each}
  <option value="livre">Escolher os m²…</option>
</select>
{#if app.tamanho.modo === 'livre'}
  <input class="input w-28" inputmode="decimal" placeholder="Acima de m²" aria-label="Acima de quantos m²"
    value={app.tamanho.acima_de ?? ''} onchange={(e) => limite('acima_de', e.currentTarget.value)} data-acima-de />
  <input class="input w-28" inputmode="decimal" placeholder="Até m²" aria-label="Até quantos m²"
    value={app.tamanho.ate ?? ''} onchange={(e) => limite('ate', e.currentTarget.value)} data-ate />
{/if}
<select class="input w-44" aria-label="Pessoa jurídica ou física" bind:value={app.pessoa} data-pessoa>
  <option value={null}>PJ e PF</option>
  <option value="juridica">Só pessoa jurídica</option>
  <option value="fisica">Só pessoa física</option>
</select>
{#if comOrdem}
  <select class="input w-60" aria-label="Ordem" bind:value={app.ordem} data-ordem>
    {#each ORDENS as o (o.id)}<option value={o.id}>{o.rotulo}</option>{/each}
  </select>
{/if}
