<script lang="ts">
  // Ctrl+K: paleta de comandos + busca global (empresa, CNPJ, OS, proposta…).
  import { chamar } from '../api';
  import { ir } from '../rota.svelte';
  import type { ResultadoBusca } from '../tipos';

  /** `atalhos`: telas e criação, da tabela de rotas dos módulos (o App entrega). */
  let { aberto = $bindable(false), atalhos = [] }:
    { aberto?: boolean; atalhos?: { grupo: string; rotulo: string; caminho: string }[] } = $props();

  type Item = { rotulo: string; dica?: string; grupo: string; acao: () => void };

  const comandos: Item[] = $derived(atalhos.map((a) => ({ grupo: a.grupo, rotulo: a.rotulo, acao: () => ir(a.caminho) })));

  const rotas: Record<string, (r: ResultadoBusca) => string> = {
    empresa: (r) => `/empresas/${r.id}`,
    contato: (r) => `/empresas/${r.id}?aba=contatos`,
    oportunidade: (r) => `/oportunidades/${r.id}`,
    proposta: (r) => `/propostas/${r.id}`,
  };
  const nomesTipo: Record<string, string> = {
    empresa: 'Empresa', contato: 'Contato', oportunidade: 'Oportunidade', proposta: 'Proposta',
  };

  let texto = $state('');
  let resultados = $state<ResultadoBusca[]>([]);
  let ativo = $state(0);
  let campo: HTMLInputElement | undefined = $state();
  let timer: ReturnType<typeof setTimeout> | undefined;

  const itens = $derived.by<Item[]>(() => {
    const t = texto.trim().toLowerCase();
    const cmds = t ? comandos.filter((c) => c.rotulo.toLowerCase().includes(t)) : comandos;
    const res: Item[] = resultados.map((r) => ({
      grupo: 'Resultados',
      rotulo: r.titulo,
      dica: `${nomesTipo[r.tipo]}${r.subtitulo ? ' · ' + r.subtitulo : ''}`,
      acao: () => ir((rotas[r.tipo] ?? rotas.empresa)(r)),
    }));
    return [...res, ...cmds];
  });

  $effect(() => {
    if (aberto) {
      texto = '';
      resultados = [];
      ativo = 0;
      setTimeout(() => campo?.focus(), 0);
    }
  });

  function buscar() {
    ativo = 0;
    clearTimeout(timer);
    const t = texto;
    if (t.trim().length < 2) {
      resultados = [];
      return;
    }
    timer = setTimeout(async () => {
      try {
        const r = await chamar('busca_global', { texto: t });
        if (t === texto) resultados = r;
      } catch {
        resultados = [];
      }
    }, 120);
  }

  function executar(i: Item) {
    aberto = false;
    i.acao();
  }

  function tecla(e: KeyboardEvent) {
    if (e.key === 'ArrowDown') { e.preventDefault(); ativo = Math.min(ativo + 1, itens.length - 1); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); ativo = Math.max(ativo - 1, 0); }
    else if (e.key === 'Enter') { e.preventDefault(); if (itens[ativo]) executar(itens[ativo]); }
    else if (e.key === 'Escape') { e.preventDefault(); aberto = false; }
  }
</script>

{#if aberto}
  <div class="fixed inset-0 z-50 flex items-start justify-center bg-black/40 p-4 pt-[12vh]" role="presentation"
    onmousedown={(e) => { if (e.target === e.currentTarget) aberto = false; }}>
    <div class="card w-full max-w-xl overflow-hidden" role="dialog" aria-label="Paleta de comandos">
      <input bind:this={campo} class="w-full border-b border-borda bg-transparent px-4 py-3 text-[15px] outline-none placeholder:text-texto-3"
        placeholder="Buscar empresa, CNPJ, OS, proposta… ou digitar um comando"
        bind:value={texto} oninput={buscar} onkeydown={tecla} />
      <ul class="max-h-[50vh] overflow-y-auto py-1">
        {#each itens as it, i (it.grupo + it.rotulo + (it.dica ?? '') + i)}
          {#if i === 0 || itens[i - 1].grupo !== it.grupo}
            <li class="px-4 pt-2 pb-1 text-[10px] font-semibold tracking-wider text-texto-3 uppercase">{it.grupo}</li>
          {/if}
          <li>
            <button class="flex w-full items-baseline gap-2 px-4 py-1.5 text-left {i === ativo ? 'bg-acento-suave' : ''}"
              onmouseenter={() => (ativo = i)} onclick={() => executar(it)}>
              <span class="text-[13px] text-texto">{it.rotulo}</span>
              {#if it.dica}<span class="truncate text-[11px] text-texto-3">{it.dica}</span>{/if}
            </button>
          </li>
        {:else}
          <li class="px-4 py-6 text-center text-[13px] text-texto-3">Nada encontrado</li>
        {/each}
      </ul>
      <div class="flex gap-3 border-t border-borda bg-superficie-2 px-4 py-1.5 text-[11px] text-texto-3">
        <span><span class="kbd">↑↓</span> navegar</span><span><span class="kbd">Enter</span> abrir</span><span><span class="kbd">Esc</span> fechar</span>
      </div>
    </div>
  </div>
{/if}
