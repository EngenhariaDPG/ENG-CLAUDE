<script lang="ts">
  // Seções do documento da proposta: o engenheiro cria, renomeia, reordena e apaga (2.9).
  import type { Secao } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';

  let { secoes = $bindable(), editavel, onmudou }: { secoes: Secao[]; editavel: boolean; onmudou: () => void } = $props();

  function mover(i: number, d: number) {
    const j = i + d;
    if (j < 0 || j >= secoes.length) return;
    const l = [...secoes];
    [l[i], l[j]] = [l[j], l[i]];
    secoes = l;
    onmudou();
  }
  function remover(i: number) {
    if (secoes[i].texto.trim() && !confirm(`Tirar a seção "${secoes[i].titulo}" da proposta?`)) return;
    secoes = secoes.filter((_, k) => k !== i);
    onmudou();
  }
  function nova(titulo = '') {
    secoes = [...secoes, { titulo, texto: '' }];
    onmudou();
  }
  const SUGESTOES = ['Escopo dos serviços', 'Premissas', 'Não está incluso', 'Entregáveis', 'Normas aplicáveis', 'Responsabilidades do contratante', 'Prazo por etapa', 'Garantia'];
  const faltam = $derived(SUGESTOES.filter((s) => !secoes.some((x) => x.titulo.trim().toLowerCase() === s.toLowerCase())));
</script>

<div class="flex flex-col gap-3 p-4">
  {#each secoes as s, i (i)}
    <div class="rounded-[2px] border border-borda bg-superficie-2/40">
      <div class="flex items-center gap-1 border-b border-borda px-2 py-1">
        <span class="w-5 text-center font-mono text-[11px] text-texto-3">{i + 1}</span>
        <input class="input h-7 flex-1 border-transparent bg-transparent font-semibold" disabled={!editavel} bind:value={s.titulo} oninput={onmudou} placeholder="Título da seção" />
        {#if editavel}
          <button class="btn btn-fantasma btn-sm" title="Subir" disabled={i === 0} onclick={() => mover(i, -1)}>↑</button>
          <button class="btn btn-fantasma btn-sm" title="Descer" disabled={i === secoes.length - 1} onclick={() => mover(i, 1)}>↓</button>
          <button class="btn btn-fantasma btn-sm text-perigo" title="Tirar a seção" onclick={() => remover(i)}><Icone nome="lixo" tamanho={13} /></button>
        {/if}
      </div>
      <textarea class="input min-h-[5rem] w-full resize-y rounded-none border-0 bg-transparent text-[13px]" rows={Math.min(14, Math.max(3, s.texto.split('\n').length + 1))}
        disabled={!editavel} bind:value={s.texto} oninput={onmudou} placeholder="Texto da seção (cada linha vira uma linha no documento)"></textarea>
    </div>
  {:else}
    <p class="py-4 text-center text-[13px] text-texto-3">Sem seções. Use um modelo ou crie as suas.</p>
  {/each}
  {#if editavel}
    <div class="flex flex-wrap items-center gap-1.5">
      <button class="btn btn-sm" onclick={() => nova()}><Icone nome="mais" tamanho={13} />Seção</button>
      {#each faltam.slice(0, 6) as f (f)}<button class="btn btn-fantasma btn-sm text-texto-2" onclick={() => nova(f)}>+ {f}</button>{/each}
    </div>
  {/if}
</div>
