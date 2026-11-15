<script lang="ts">
  // Pede o motivo (cancelar um título, estornar uma baixa): nada é apagado, fica o porquê.
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import { tratar } from '../contexto';

  let {
    aberto = $bindable(false),
    titulo,
    rotulo,
    onconfirmar,
  }: { aberto?: boolean; titulo: string; rotulo: string; onconfirmar: (motivo: string) => Promise<unknown> } = $props();

  let motivo = $state('');
  $effect(() => {
    if (aberto) {
      motivo = '';
      form.limpar();
    }
  });
  const form = new Formulario(async () => {
    await onconfirmar(motivo);
    aberto = false;
  }, tratar);
</script>

<FormModal bind:aberto {titulo} {form} {rotulo} tom="perigo" largura="max-w-md">
  <Campo rotulo="Motivo" obrigatorio classe="inteiro" erro={form.de('motivo', 'Diga o motivo')}><input class="input" bind:value={motivo} /></Campo>
</FormModal>
