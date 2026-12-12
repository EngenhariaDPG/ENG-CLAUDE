<script lang="ts">
  // O ícone próprio de uma área (fase 19, F19-R03): o quadrado na cor suave da área e o desenho em duas camadas (a
  // área cheia transparente e as linhas na cor forte). O tamanho é do quadrado, em pixels.
  import { iconeApp } from './iconesApp';

  let { nome, tamanho = 48 }: { nome: string; tamanho?: number } = $props();
  const i = $derived(iconeApp(nome));
</script>

{#if i}
  <span class="inline-flex flex-none items-center justify-center rounded-[22%]" aria-hidden="true" data-icone-app={nome}
    style="width:{tamanho}px;height:{tamanho}px;background:var(--app-{i.cor}-suave)">
    <svg viewBox="0 0 48 48" width={tamanho * 0.64} height={tamanho * 0.64} fill="none" stroke="var(--app-{i.cor})"
      stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">
      {#each i.f as d (d)}<path {d} fill="var(--app-{i.cor})" fill-opacity="0.22" stroke="none" />{/each}
      {#each i.l as d (d)}<path {d} />{/each}
    </svg>
  </span>
{/if}
