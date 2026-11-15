<script lang="ts">
  // A proposta como o cliente vai ver, para imprimir ou salvar em PDF (o quadro é o comum do ERP).
  import { chamar } from '../../api';
  import DocumentoModal from '../../ui/DocumentoModal.svelte';

  let { aberto = $bindable(false), id }: { aberto?: boolean; id: number } = $props();
</script>

<DocumentoModal bind:aberto titulo="Proposta" carregar={() => chamar('orcamento_documento', { id })} />
