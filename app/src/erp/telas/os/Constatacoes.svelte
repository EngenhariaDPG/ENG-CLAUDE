<script lang="ts">
  // O que foi feito (o relato, obrigatório para concluir) e as não conformidades encontradas, com a
  // gravidade e a recomendação para o cliente. Tudo vai no relatório.
  import type { NaoConformidade } from '../../gerado/api';
  import Campo from '$lib/ui/Campo.svelte';
  import { GRAVIDADES } from './comum';
  import SugestaoTexto from '../../ui/SugestaoTexto.svelte';

  let {
    relato = $bindable(),
    naoConformidades = $bindable(),
    editavel,
    osId = null,
  }: { relato: string | null; naoConformidades: NaoConformidade[]; editavel: boolean; osId?: number | null } = $props();

  const nova = (): NaoConformidade => ({ descricao: '', gravidade: 'media', recomendacao: null });
</script>

<div class="p-4">
  <!-- o relato sugerido parte do checklist, das horas, dos materiais e das não conformidades salvos (0.8) -->
  {#if editavel}<div class="mb-2"><SugestaoTexto cmd="sugestao_relato" id={osId} rotulo="Sugerir o relato" dica="A partir do que está salvo: salve antes o checklist, as horas e os materiais" onusar={(t) => (relato = t)} /></div>{/if}
  <Campo rotulo="O que foi feito" obrigatorio dica="Vai no relatório para o cliente">
    <textarea class="input" rows="4" disabled={!editavel} value={relato ?? ''} oninput={(e) => (relato = e.currentTarget.value || null)} placeholder="Limpeza dos filtros e da bandeja; medições dentro do padrão, exceto…"></textarea>
  </Campo>
</div>
<div class="border-t border-borda px-4 pt-3 pb-1 text-[12px] font-medium text-texto-2">Não conformidades</div>
<div class="overflow-x-auto">
  <table class="tabela">
    <thead><tr><th>O que foi encontrado</th><th class="w-52">Gravidade</th><th>Recomendação</th>{#if editavel}<th class="w-8"></th>{/if}</tr></thead>
    <tbody>
      {#each naoConformidades as n, i (i)}
        <tr>
          <td><input class="input" disabled={!editavel} bind:value={n.descricao} aria-label="Não conformidade" /></td>
          <td><select class="input" disabled={!editavel} bind:value={n.gravidade} aria-label="Gravidade">{#each Object.entries(GRAVIDADES) as [g, r] (g)}<option value={g}>{r}</option>{/each}</select></td>
          <td><input class="input" disabled={!editavel} value={n.recomendacao ?? ''} oninput={(e) => (n.recomendacao = e.currentTarget.value || null)} aria-label="Recomendação" /></td>
          {#if editavel}<td><button type="button" class="btn btn-fantasma btn-sm" title="Tirar" onclick={() => naoConformidades.splice(i, 1)}>×</button></td>{/if}
        </tr>
      {:else}
        <tr><td colspan="4" class="py-3 text-center text-[13px] text-texto-3">Nenhuma.</td></tr>
      {/each}
    </tbody>
  </table>
</div>
{#if editavel}<div class="px-4 py-2"><button type="button" class="btn btn-sm" onclick={() => naoConformidades.push(nova())}>+ Não conformidade</button></div>{/if}
