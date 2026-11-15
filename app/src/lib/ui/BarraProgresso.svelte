<script lang="ts">
  import type { Progresso } from '../tipos';
  import { tamanho } from '../formato';
  let { p, oncancelar }: { p: Progresso; oncancelar?: () => void } = $props();
  const pct = $derived(p.total > 0 ? Math.min(100, Math.round((p.feito / p.total) * 100)) : null);
</script>

<div class="rounded-[2px] border border-acento/25 bg-acento-suave/50 px-3 py-2.5">
  <div class="mb-1.5 flex items-center justify-between gap-3 text-[12px]">
    <span class="font-medium text-texto">{p.titulo}</span>
    {#if oncancelar}<button class="btn btn-fantasma btn-sm" onclick={oncancelar}>Cancelar</button>{/if}
  </div>
  <div class="h-1.5 overflow-hidden rounded-full bg-borda">
    {#if pct === null}
      <div class="h-1.5 w-1/3 animate-pulse rounded-full bg-acento"></div>
    {:else}
      <div class="h-1.5 rounded-full bg-acento transition-all" style="width: {pct}%"></div>
    {/if}
  </div>
  <div class="mt-1 flex justify-between gap-3 text-[11px] text-texto-2">
    <span class="truncate">{p.etapa || 'Preparando…'}</span>
    {#if pct !== null}
      <span class="shrink-0 tabular-nums">{pct}%{#if p.unidade === 'bytes'} · {tamanho(p.feito)} de {tamanho(p.total)}{/if}</span>
    {/if}
  </div>
</div>
