<script module lang="ts">
  /** Uma ação do menu "…" ou a ação principal. */
  export interface AcaoFicha {
    rotulo: string;
    acao: () => void;
    desligada?: boolean;
    /** ação que desfaz ou arquiva: aparece em vermelho no menu */
    perigo?: boolean;
  }
</script>

<script lang="ts">
  // O cabeçalho das fichas (F3-R01, ADR 0049), para os dois programas: o caminho no alto (Clientes ›
  // cliente › projeto › item), o código, o nome e a situação; à direita, uma só ação principal, os
  // botões secundários que a ficha quiser (`botoes`) e o menu de ações ("…") com o resto. Embaixo do
  // nome, o que a ficha passar em `detalhe` (CNPJ, cidade, telefone…) e em `abaixo` (a barra de etapas).
  import type { Snippet } from 'svelte';
  import Badge from '../Badge.svelte';
  import type { Tom } from '../../formato';

  let {
    caminho = [],
    codigo,
    titulo,
    situacao,
    principal,
    acoes = [],
    detalhe,
    botoes,
    abaixo,
  }: {
    caminho?: { rotulo: string; href?: string }[];
    codigo?: string;
    titulo: string;
    situacao?: { texto: string; tom: Tom };
    principal?: AcaoFicha;
    acoes?: AcaoFicha[];
    detalhe?: Snippet;
    botoes?: Snippet;
    abaixo?: Snippet;
  } = $props();

  let menu = $state(false);
  let raiz: HTMLElement | undefined = $state();
  function fora(e: MouseEvent) {
    if (menu && raiz && !raiz.contains(e.target as Node)) menu = false;
  }
</script>

<svelte:window onmousedown={fora} onkeydown={(e) => { if (e.key === 'Escape') menu = false; }} />

<header class="mb-4 space-y-2" data-ficha-cabecalho>
  {#if caminho.length}
    <nav aria-label="Caminho" class="flex flex-wrap items-center gap-1 text-[12px] text-texto-3">
      {#each caminho as c, i (i)}
        {#if c.href}<a class="hover:text-acento hover:underline" href={c.href}>{c.rotulo}</a>{:else}<span>{c.rotulo}</span>{/if}
        {#if i < caminho.length - 1}<span aria-hidden="true">›</span>{/if}
      {/each}
    </nav>
  {/if}
  <div class="flex flex-wrap items-start justify-between gap-3">
    <div class="min-w-0">
      <div class="flex flex-wrap items-center gap-2">
        {#if codigo}<span class="font-mono text-[12px] text-texto-3">{codigo}</span>{/if}
        <h1 class="text-lg font-semibold">{titulo}</h1>
        {#if situacao}<Badge texto={situacao.texto} tom={situacao.tom} />{/if}
      </div>
      {#if detalhe}<div class="mt-1 flex flex-wrap items-center gap-x-3 gap-y-1 text-[12px] text-texto-2">{@render detalhe()}</div>{/if}
    </div>
    <div class="flex shrink-0 items-center gap-2">
      {#if botoes}{@render botoes()}{/if}
      {#if principal}
        <button class="btn btn-primario" disabled={principal.desligada} onclick={principal.acao}>{principal.rotulo}</button>
      {/if}
      {#if acoes.length}
        <div class="relative" bind:this={raiz}>
          <button class="btn" aria-haspopup="menu" aria-expanded={menu} aria-label="Mais ações" title="Mais ações" onclick={() => (menu = !menu)}>…</button>
          {#if menu}
            <div role="menu" class="absolute top-full right-0 z-30 mt-1 min-w-52 rounded-[3px] border border-borda bg-superficie py-1 shadow-lg">
              {#each acoes as a (a.rotulo)}
                <button role="menuitem" class="block w-full px-3 py-1.5 text-left text-[13px] hover:bg-superficie-2 disabled:opacity-50 {a.perigo ? 'text-perigo' : ''}"
                  disabled={a.desligada} onclick={() => { menu = false; a.acao(); }}>{a.rotulo}</button>
              {/each}
            </div>
          {/if}
        </div>
      {/if}
    </div>
  </div>
  {#if abaixo}{@render abaixo()}{/if}
</header>
