<script lang="ts">
  // "Novo projeto" na janela curta (F6-R04): o cliente, o título, o começo e a entrega combinada.
  // O responsável, o local, o valor previsto, o escopo e o cronograma se completam na ficha do
  // projeto, que abre depois de criar. Pela ficha do cliente, ele vem travado.
  import { chamar } from '../../api';
  import type { DadosProjeto } from '../../gerado/api';
  import { hojeISO } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario, recusar } from '$lib/kit/formulario.svelte';
  import EscolherCliente from './EscolherCliente.svelte';

  let { aberto = $bindable(false), cliente = null }: { aberto?: boolean; cliente?: number | null } = $props();
  const vazio = (): DadosProjeto => ({
    parceiro_id: cliente ?? 0, titulo: '', descricao: null, responsavel: null, local: null, inicio: hojeISO(),
    entrega_prevista: null, valor_previsto: null, calendario: 'uteis', observacoes: null,
  });
  let d = $state<DadosProjeto>(vazio());

  $effect(() => {
    if (!aberto) return;
    form.limpar();
    d = vazio();
  });

  const form = new Formulario(async () => {
    if (!d.parceiro_id) recusar('parceiro_id', 'Escolha o cliente');
    const p = await chamar('projeto_salvar', { dados: d });
    toast.ok(`Projeto ${p.resumo.codigo} criado`);
    aberto = false;
    ir(`/projetos/${p.resumo.id}`);
  });
</script>

<FormModal bind:aberto titulo="Novo projeto" {form} rotulo="Criar o projeto" rotuloSalvando="Criando…">
  <EscolherCliente bind:valor={d.parceiro_id} travado={!!cliente} erro={form.de('parceiro_id', 'Escolha o cliente')} />
  <Campo rotulo="Título" obrigatorio erro={form.de('titulo', 'Dê um título ao projeto')} classe="inteiro">
    <input class="input" bind:value={d.titulo} maxlength="200" placeholder="Ex.: Inspeção NR-13 da caldeira 2" />
  </Campo>
  <Campo rotulo="Começo" dica="O cronograma parte daqui"><input class="input" type="date" bind:value={d.inicio} /></Campo>
  <Campo rotulo="Entrega combinada" erro={form.de('entrega_prevista', 'Confira a data')}><input class="input" type="date" bind:value={d.entrega_prevista} /></Campo>
</FormModal>
