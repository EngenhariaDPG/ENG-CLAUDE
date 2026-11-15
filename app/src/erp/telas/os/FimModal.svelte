<script lang="ts">
  // Concluir (quando foi feita e quem recebeu pelo cliente) ou cancelar (o motivo) a OS. As regras
  // (checklist obrigatório e relato para concluir) ficam no servidor.
  import { chamar } from '../../api';
  import type { OsCompleta } from '../../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { hojeISO } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';

  let {
    aberto = $bindable(false),
    tipo,
    os,
    onfeito,
  }: { aberto?: boolean; tipo: 'concluir' | 'cancelar'; os: OsCompleta; onfeito: (o: OsCompleta) => void } = $props();

  let em = $state(hojeISO());
  let recebido = $state('');
  let cargo = $state('');
  let motivo = $state('');

  $effect(() => {
    if (!aberto) return;
    form.limpar();
    em = hojeISO();
    recebido = cargo = motivo = '';
  });

  const form = new Formulario(async () => {
    const r =
      tipo === 'concluir'
        ? await chamar('os_concluir', { id: os.id, conclusao: { executada_em: em || null, recebido_por: recebido || null, cargo: cargo || null } })
        : await chamar('os_cancelar', { id: os.id, cancelamento: { motivo, em: em || null } });
    toast.ok(tipo === 'concluir' ? 'OS concluída' : 'OS cancelada');
    aberto = false;
    onfeito(r);
  });
</script>

<FormModal bind:aberto titulo={tipo === 'concluir' ? 'Concluir a OS' : 'Cancelar a OS'} {form} rotulo={tipo === 'concluir' ? 'Concluir' : 'Cancelar a OS'} tom={tipo === 'concluir' ? 'ok' : 'perigo'} podeSalvar={tipo === 'cancelar' || !os.pendencias.length}>
  {#if tipo === 'concluir'}
    {#if os.pendencias.length}
      <div class="inteiro rounded-[2px] bg-alerta-suave px-3 py-2 text-[13px] text-alerta">
        Salve a OS depois de: {os.pendencias.join('; ')}.
      </div>
    {/if}
    <Campo rotulo="Feita em" erro={form.de('executada_em', 'Não pode ser no futuro')}><input class="input" type="date" bind:value={em} /></Campo>
    <div></div>
    <Campo rotulo="Quem recebeu pelo cliente" dica="Sai na assinatura do relatório"><input class="input" bind:value={recebido} /></Campo>
    <Campo rotulo="Cargo"><input class="input" bind:value={cargo} /></Campo>
  {:else}
    <Campo rotulo="Por que não vai acontecer" obrigatorio classe="inteiro" erro={form.de('motivo', 'Diga o motivo')}><input class="input" bind:value={motivo} placeholder="Cliente remarcou para o mês que vem" /></Campo>
    <Campo rotulo="Em" erro={form.de('em', 'Não pode ser no futuro')}><input class="input" type="date" bind:value={em} /></Campo>
  {/if}
</FormModal>
