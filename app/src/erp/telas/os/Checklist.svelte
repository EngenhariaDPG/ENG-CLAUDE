<script lang="ts">
  // O checklist da execução: cada item com a situação (OK, Não OK, N/A) e a observação (a medição,
  // o que foi visto). Os obrigatórios (*) precisam ser marcados para concluir. Dá para acrescentar
  // item à mão ou o checklist inteiro de um serviço do catálogo.
  import { chamar, tratarErro } from '../../api';
  import type { ResumoServico, Verificacao } from '../../gerado/api';
  import { SITUACOES } from './comum';

  let { itens = $bindable(), editavel, servicos }: { itens: Verificacao[]; editavel: boolean; servicos: ResumoServico[] } = $props();

  let servico = $state('');
  async function doCatalogo() {
    if (!servico) return;
    try {
      itens.push(...(await chamar('os_checklist_do_servico', { servico_id: Number(servico) })));
      servico = '';
    } catch (e) {
      tratarErro(e);
    }
  }
  const novo = (): Verificacao => ({ texto: '', obrigatorio: false, situacao: 'pendente', obs: null, servico: null });
  const feitos = $derived(itens.filter((i) => i.situacao !== 'pendente').length);
</script>

<div class="px-4 pt-2 text-[12px] text-texto-2">{feitos} de {itens.length} marcados</div>
<div class="divide-y divide-borda">
  {#each itens as it, i (i)}
    <div class="flex flex-wrap items-center gap-2 px-4 py-2">
      <div class="min-w-48 flex-1">
        {#if editavel && !it.servico}
          <input class="input" bind:value={it.texto} placeholder="O que conferir ou fazer" aria-label="Item" />
        {:else}
          <span class="text-[13px] {it.obrigatorio ? 'font-medium' : ''}">{it.texto}{#if it.obrigatorio}<span class="text-perigo"> *</span>{/if}</span>
          {#if it.servico}<span class="ml-1 text-[11px] text-texto-3">{it.servico}</span>{/if}
        {/if}
      </div>
      <div class="flex gap-1" role="group" aria-label={`Situação de ${it.texto}`}>
        {#each SITUACOES as [s, curto, longo] (s)}
          <button type="button" title={longo} disabled={!editavel}
            class="btn btn-sm {it.situacao === s ? (s === 'ok' ? 'btn-ok' : s === 'nao_ok' ? 'btn-perigo' : 'btn-primario') : ''}"
            onclick={() => (it.situacao = it.situacao === s ? 'pendente' : s)}>{curto}</button>
        {/each}
      </div>
      <input class="input w-48" disabled={!editavel} value={it.obs ?? ''} oninput={(e) => (it.obs = e.currentTarget.value || null)} placeholder="Observação / medição" aria-label="Observação" />
      {#if editavel}<button type="button" class="btn btn-fantasma btn-sm" title="Tirar" onclick={() => itens.splice(i, 1)}>×</button>{/if}
    </div>
  {:else}
    <p class="px-4 py-3 text-[13px] text-texto-3">Sem checklist. Acrescente do catálogo ou à mão.</p>
  {/each}
</div>
{#if editavel}
  <div class="flex flex-wrap items-center gap-2 px-4 py-2">
    <button type="button" class="btn btn-sm" onclick={() => itens.push(novo())}>+ Item</button>
    <select class="input ml-auto w-64" bind:value={servico} aria-label="Serviço do catálogo">
      <option value="">Checklist de um serviço…</option>
      {#each servicos as s (s.id)}<option value={String(s.id)}>{s.nome}</option>{/each}
    </select>
    <button type="button" class="btn btn-sm" disabled={!servico} onclick={doCatalogo}>+ Do catálogo</button>
  </div>
{/if}
