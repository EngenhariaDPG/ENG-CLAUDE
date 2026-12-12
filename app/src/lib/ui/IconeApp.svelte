<script lang="ts">
  // O ícone próprio de uma área (fase 19, F19-R03): o quadrado na cor suave da área e o desenho em duas camadas (a
  // área cheia transparente e as linhas na cor forte). O tamanho é do quadrado, em pixels.
  // As quatro cores (forte e suave, no claro e no escuro) vão no elemento por `style:--…` (o CSSOM: a política de
  // segurança do Tauri recusa <style> criado na hora); o `app.css` escolhe as do tema na classe `icone-app`.
  import { coresApp, iconeApp } from './iconesApp';

  let { nome, tamanho = 48 }: { nome: string; tamanho?: number } = $props();
  const i = $derived(iconeApp(nome));
  const c = $derived(i ? coresApp(i.cor) : undefined);
</script>

{#if i && c}
  <span class="icone-app inline-flex flex-none items-center justify-center rounded-[22%]" aria-hidden="true" data-icone-app={nome}
    style:width="{tamanho}px" style:height="{tamanho}px"
    style:--forte-claro={c.claro[0]} style:--suave-claro={c.claro[1]} style:--forte-escuro={c.escuro[0]} style:--suave-escuro={c.escuro[1]}>
    <svg viewBox="0 0 48 48" width={tamanho * 0.64} height={tamanho * 0.64} fill="none" stroke="currentColor"
      stroke-width="2.4" stroke-linecap="round" stroke-linejoin="round">
      {#each i.f as d (d)}<path {d} fill="currentColor" fill-opacity="0.22" stroke="none" />{/each}
      {#each i.l as d (d)}<path {d} />{/each}
    </svg>
  </span>
{/if}
