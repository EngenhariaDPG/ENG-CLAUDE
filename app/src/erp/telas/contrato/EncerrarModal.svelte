<script lang="ts">
  // O fim do contrato ativo: encerrar (cumprido, fim da vigência) ou cancelar (interrompido), com o
  // motivo e a data. As parcelas que sobram são canceladas no servidor (`parcelas::ao_terminar`).
  import { chamar } from '../../api';
  import type { ContratoCompleto, MotivoEncerramento, StatusContrato } from '../../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { hojeISO } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import { MOTIVOS_FIM } from './comum';

  let { aberto = $bindable(false), c, onfeito }: { aberto?: boolean; c: ContratoCompleto; onfeito: (c: ContratoCompleto) => void } = $props();

  let status = $state<StatusContrato>('encerrado');
  let motivo = $state<MotivoEncerramento>('concluido');
  let em = $state(hojeISO());
  let obs = $state('');

  // os motivos que servem para cada um (cancelar não é "concluído")
  const motivos = $derived(
    Object.entries(MOTIVOS_FIM).filter(([k]) => status === 'encerrado' || (k !== 'concluido' && k !== 'fim_da_vigencia')) as [MotivoEncerramento, string][],
  );
  $effect(() => {
    if (!motivos.some(([k]) => k === motivo)) motivo = motivos[0][0];
  });
  $effect(() => {
    if (!aberto) return;
    form.limpar();
    status = 'encerrado';
    motivo = c.dados.tipo === 'recorrente' ? 'fim_da_vigencia' : 'concluido';
    em = hojeISO();
    obs = '';
  });

  const form = new Formulario(async () => {
    const r = await chamar('contrato_terminar', { id: c.id, encerramento: { status, motivo, obs: obs || null, em: em || null } });
    toast.ok(status === 'cancelado' ? 'Contrato cancelado' : 'Contrato encerrado');
    aberto = false;
    onfeito(r);
  });
</script>

<FormModal bind:aberto titulo="Encerrar ou cancelar" {form} rotulo={status === 'cancelado' ? 'Cancelar o contrato' : 'Encerrar o contrato'} tom={status === 'cancelado' ? 'perigo' : 'primario'}>
  <div class="inteiro flex gap-4 text-[13px]">
    <label class="flex items-center gap-1"><input type="radio" bind:group={status} value="encerrado" /> Encerrar (cumprido)</label>
    <label class="flex items-center gap-1"><input type="radio" bind:group={status} value="cancelado" /> Cancelar (interrompido)</label>
  </div>
  <Campo rotulo="Motivo" erro={form.de('motivo', 'Escolha o motivo')}><select class="input" bind:value={motivo}>{#each motivos as [k, r] (k)}<option value={k}>{r}</option>{/each}</select></Campo>
  <Campo rotulo="Em" erro={form.de('em', 'Não pode ser no futuro')}><input class="input" type="date" bind:value={em} /></Campo>
  <Campo rotulo="Observação" classe="inteiro" erro={form.de('obs', 'Explique o motivo')}><textarea class="input" rows="2" bind:value={obs}></textarea></Campo>
  <p class="inteiro text-[12px] text-texto-2">
    {status === 'cancelado'
      ? 'As parcelas que vencem depois desta data (e as sem data) deixam de valer.'
      : 'As parcelas de períodos depois deste mês deixam de valer; a parcela "na entrega" passa a vencer nesta data.'}
  </p>
</FormModal>
