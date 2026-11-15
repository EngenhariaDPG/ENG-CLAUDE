<script lang="ts">
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import { chamar } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { agoraISO, somarDias, hojeISO, TIPO_ATIVIDADE } from '$lib/formato';
  import type { Atividade, TipoAtividade } from '$lib/tipos';

  let { aberto = $bindable(false), empresaId, oportunidadeId = null, onsalvo }:
    { aberto?: boolean; empresaId: number; oportunidadeId?: number | null; onsalvo?: (a: Atividade) => void } = $props();

  let tipo = $state<TipoAtividade>('ligacao');
  let descricao = $state('');
  let modo = $state<'registro' | 'agendar'>('registro');
  let quando = $state(agoraISO().slice(0, 16));
  let proxima = $state('');

  $effect(() => {
    if (aberto) {
      form.limpar();
      tipo = 'ligacao';
      descricao = '';
      modo = 'registro';
      quando = agoraISO().slice(0, 16);
      proxima = oportunidadeId ? somarDias(hojeISO(), 3) : '';
    }
  });

  const form = new Formulario(async () => {
    const r = await chamar('atividade_registrar', {
      dados: {
        empresa_id: empresaId,
        oportunidade_id: oportunidadeId,
        tipo,
        descricao,
        data: quando.length === 16 ? quando + ':00' : quando,
        concluida: modo === 'registro',
        proxima_atividade_em: modo === 'registro' && proxima ? proxima : null,
      },
    });
    toast.ok(modo === 'registro' ? 'Atividade registrada' : 'Follow-up agendado');
    aberto = false;
    onsalvo?.(r);
  });
</script>

<FormModal bind:aberto titulo="Registrar atividade" {form} classe="">
  <div class="mb-3 inline-flex rounded-[2px] border border-borda-forte p-0.5 text-[13px]">
    <button type="button" class="rounded px-3 py-1 {modo === 'registro' ? 'bg-acento text-white dark:text-[#0f141b]' : ''}" onclick={() => (modo = 'registro')}>Aconteceu</button>
    <button type="button" class="rounded px-3 py-1 {modo === 'agendar' ? 'bg-acento text-white dark:text-[#0f141b]' : ''}" onclick={() => { modo = 'agendar'; quando = somarDias(hojeISO(), 1) + 'T09:00'; }}>Agendar follow-up</button>
  </div>
  <form class="grade-form" onsubmit={(e) => { e.preventDefault(); form.enviar(); }}>
    <Campo rotulo="Tipo">
      <select class="input" bind:value={tipo}>
        {#each Object.entries(TIPO_ATIVIDADE) as [k, v] (k)}<option value={k}>{v}</option>{/each}
      </select>
    </Campo>
    <Campo rotulo={modo === 'registro' ? 'Quando' : 'Para quando'}>
      <input class="input" type="datetime-local" bind:value={quando} />
    </Campo>
    <Campo rotulo="Descrição" obrigatorio classe="inteiro" erro={form.de('descricao', 'Obrigatório')}>
      <textarea class="input" rows="3" bind:value={descricao} placeholder={modo === 'registro' ? 'O que foi conversado?' : 'O que precisa ser feito?'}></textarea>
    </Campo>
    {#if oportunidadeId && modo === 'registro'}
      <Campo rotulo="Próximo follow-up da oportunidade" dica="Oportunidade sem próxima atividade aparece em alerta no painel">
        <input class="input" type="date" bind:value={proxima} />
      </Campo>
    {/if}
    <button type="submit" class="hidden">Salvar</button>
  </form>
</FormModal>
