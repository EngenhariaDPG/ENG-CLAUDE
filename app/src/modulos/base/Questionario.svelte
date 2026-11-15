<script lang="ts">
  import { executar } from '$lib/api';
  import { paraDecimal } from '$lib/formato';
  import Modal from '$lib/ui/Modal.svelte';
  import Campo from '$lib/ui/Campo.svelte';

  let { aberto = $bindable(false), onsalvo }: { aberto?: boolean; onsalvo?: () => void } = $props();
  let fora = $state('');
  let eng = $state('');
  let dor = $state('');

  $effect(() => {
    if (aberto) {
      fora = '';
      eng = '';
      dor = '';
    }
  });

  async function salvar() {
    const r = await executar(
      'uso_responder',
      { dados: { horas_fora_engenharia: paraDecimal(fora), horas_engenharia: paraDecimal(eng), maior_dor: dor || null } },
      'Obrigado! Resposta registrada.',
    );
    if (r) {
      aberto = false;
      onsalvo?.();
    }
  }
</script>

<Modal bind:aberto titulo="Questionário da semana (1 minuto)" largura="max-w-md" onenviar={salvar}>
  <p class="mb-3 text-[13px] text-texto-2">
    Mede se o Eng está tirando trabalho das suas costas. Responda de cabeça, sem precisão.
  </p>
  <div class="flex flex-col gap-3">
    <Campo rotulo="Horas nesta semana fora da engenharia" obrigatorio dica="Comercial, propostas, cobrança, nota, papelada, agenda">
      <input class="input w-32" inputmode="decimal" bind:value={fora} placeholder="Ex.: 12" />
    </Campo>
    <Campo rotulo="Horas de engenharia propriamente dita">
      <input class="input w-32" inputmode="decimal" bind:value={eng} placeholder="Ex.: 25" />
    </Campo>
    <Campo rotulo="O que mais tomou seu tempo fora da engenharia?">
      <input class="input" bind:value={dor} placeholder="Ex.: cobrar cliente, montar proposta" />
    </Campo>
  </div>
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Depois</button>
    <button class="btn btn-primario" onclick={salvar}>Enviar</button>
  {/snippet}
</Modal>
