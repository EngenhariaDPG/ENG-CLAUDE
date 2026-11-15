<script lang="ts">
  // Kit de formulários: janela com o formulário e o rodapé Cancelar / Salvar. Enter (ou Ctrl+Enter)
  // envia; o botão fica desligado enquanto grava. Ações extras do rodapé vão em `acoes` (à esquerda).
  import type { Snippet } from 'svelte';
  import Modal from '../ui/Modal.svelte';
  import type { Formulario } from './formulario.svelte';

  let {
    aberto = $bindable(false),
    titulo,
    form,
    largura = 'max-w-xl',
    rotulo = 'Salvar',
    rotuloSalvando = 'Salvando…',
    tom = 'primario',
    podeSalvar = true,
    classe = 'grade-form',
    acoes,
    children,
  }: {
    aberto?: boolean;
    titulo: string;
    /** o estado do formulário (`new Formulario(...)`) */
    form: Formulario;
    largura?: string;
    /** texto do botão de salvar */
    rotulo?: string;
    /** texto do botão enquanto grava */
    rotuloSalvando?: string;
    /** cor do botão de salvar */
    tom?: 'primario' | 'ok' | 'perigo';
    /** desliga o botão de salvar (ex.: falta escolher algo) */
    podeSalvar?: boolean;
    /** classe do `<form>` (padrão: a grade de duas colunas) */
    classe?: string;
    /** botões extras do rodapé, à esquerda */
    acoes?: Snippet;
    children: Snippet;
  } = $props();

  function enviar() {
    if (podeSalvar) form.enviar();
  }
</script>

<Modal bind:aberto {titulo} {largura} onenviar={enviar}>
  <form class={classe} onsubmit={(e) => { e.preventDefault(); enviar(); }}>
    {@render children()}
    <button type="submit" class="hidden">{rotulo}</button>
  </form>
  {#snippet rodape()}
    {@render acoes?.()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-{tom}" disabled={form.salvando || !podeSalvar} onclick={enviar}>{form.salvando ? rotuloSalvando : rotulo}</button>
  {/snippet}
</Modal>
