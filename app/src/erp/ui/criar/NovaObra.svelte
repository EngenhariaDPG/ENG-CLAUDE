<script lang="ts">
  // "Nova obra" na janela curta (fase 8, F8-R01): o nome, a construtora que alugou e a cidade. O
  // endereço e o contato no canteiro se completam na ficha da obra, que abre depois de criar.
  import { chamar } from '../../api';
  import type { DadosObra } from '../../gerado/api';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  let { aberto = $bindable(false) }: { aberto?: boolean } = $props();
  const vazio = (): DadosObra => ({
    nome: '', endereco: null, cidade: null, uf: null, construtora: null, contato_nome: null, contato_telefone: null, observacoes: null, cno: null,
  });
  let d = $state<DadosObra>(vazio());

  $effect(() => {
    if (!aberto) return;
    form.limpar();
    d = vazio();
  });

  const form = new Formulario(async () => {
    const o = await chamar('obra_salvar', { dados: d });
    toast.ok('Obra criada');
    aberto = false;
    ir(`/obras/${o.resumo.id}`);
  });
</script>

<FormModal bind:aberto titulo="Nova obra" {form} rotulo="Criar a obra" rotuloSalvando="Criando…">
  <Campo rotulo="Nome da obra" obrigatorio erro={form.de('nome', 'Dê um nome à obra')} classe="inteiro">
    <input class="input" bind:value={d.nome} maxlength="160" placeholder="Ex.: Residencial Exemplo, torre B" />
  </Campo>
  <Campo rotulo="Construtora" dica="A empresa da obra que alugou o equipamento"><input class="input" bind:value={d.construtora} maxlength="160" /></Campo>
  <Campo rotulo="Número do CNO" dica="Opcional: o Cadastro Nacional de Obras da Receita (00.000.00000/00)"><input class="input" bind:value={d.cno} maxlength="16" placeholder="00.000.00000/00" /></Campo>
  <Campo rotulo="Cidade"><input class="input" bind:value={d.cidade} maxlength="120" /></Campo>
</FormModal>
