<script lang="ts">
  // As fotos da OS: escolher (no programa ou no celular) manda cada foto reduzida para o cofre na
  // hora (`os_foto_anexar`); as miniaturas vêm do cofre (`os_foto`). A legenda e tirar da lista
  // valem ao salvar a OS (o arquivo fica no cofre: nada é apagado).
  import { chamar, tratarErro } from '../../api';
  import type { Foto, OsCompleta } from '../../gerado/api';
  import { toast } from '$lib/toast.svelte';
  import { reduzirFoto } from './comum';

  let {
    fotos = $bindable(),
    id,
    editavel,
    onanexada,
  }: { fotos: Foto[]; id: number | null; editavel: boolean; onanexada: (o: OsCompleta) => void } = $props();

  let enviando = $state(0);
  // as miniaturas já carregadas, pelo sha256
  let imagens = $state<Record<string, string>>({});

  $effect(() => {
    for (const f of fotos) {
      if (imagens[f.sha256] !== undefined) continue;
      imagens[f.sha256] = '';
      chamar('os_foto', { sha256: f.sha256, extensao: f.extensao })
        .then((src) => (imagens[f.sha256] = src))
        .catch(() => {});
    }
  });

  async function escolher(e: Event & { currentTarget: HTMLInputElement }) {
    const arquivos = [...(e.currentTarget.files ?? [])];
    e.currentTarget.value = '';
    if (!id) return;
    for (const a of arquivos) {
      enviando++;
      try {
        const { nome, conteudo } = await reduzirFoto(a);
        onanexada(await chamar('os_foto_anexar', { id, nome, conteudo, legenda: null }));
      } catch (erro) {
        tratarErro(erro);
      } finally {
        enviando--;
      }
    }
    if (arquivos.length) toast.ok(arquivos.length === 1 ? 'Foto anexada' : `${arquivos.length} fotos anexadas`);
  }
</script>

<div class="grid grid-cols-2 gap-3 p-4 sm:grid-cols-3 lg:grid-cols-4">
  {#each fotos as f, i (f.sha256 + i)}
    <figure class="space-y-1">
      {#if imagens[f.sha256]}
        <img src={imagens[f.sha256]} alt={f.legenda ?? `Foto ${i + 1}`} class="aspect-[4/3] w-full rounded-[2px] border border-borda object-cover" />
      {:else}
        <div class="flex aspect-[4/3] w-full items-center justify-center rounded-[2px] border border-borda text-[12px] text-texto-3">carregando…</div>
      {/if}
      <div class="flex gap-1">
        <input class="input text-[12px]" disabled={!editavel} value={f.legenda ?? ''} oninput={(e) => (f.legenda = e.currentTarget.value || null)} placeholder="Legenda" aria-label="Legenda" />
        {#if editavel}<button type="button" class="btn btn-fantasma btn-sm" title="Tirar da OS" onclick={() => fotos.splice(i, 1)}>×</button>{/if}
      </div>
    </figure>
  {/each}
  {#if editavel}
    <label class="flex aspect-[4/3] cursor-pointer flex-col items-center justify-center gap-1 rounded-[2px] border border-dashed border-borda text-[12px] text-texto-2 hover:border-acento/50 {id ? '' : 'pointer-events-none opacity-50'}">
      <span class="text-xl">+</span>
      {enviando ? `Enviando ${enviando}…` : id ? 'Fotos' : 'Salve a OS antes'}
      <input type="file" accept="image/*" multiple class="hidden" onchange={escolher} disabled={!id} aria-label="Anexar fotos" />
    </label>
  {/if}
</div>
{#if !fotos.length && !editavel}<p class="px-4 pb-3 text-[13px] text-texto-3">Sem fotos.</p>{/if}
