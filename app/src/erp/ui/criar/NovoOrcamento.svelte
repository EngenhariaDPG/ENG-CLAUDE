<script lang="ts">
  // "Novo orçamento" na janela curta (F6-R04): só o cliente e o título. Os padrões (validade,
  // impostos, margem) vêm do servidor (`orcamento_novo`); as opções e os itens se montam na ficha,
  // que abre depois de criar. De dentro de um projeto, o cliente e o título vêm dele e o orçamento
  // fica ligado ao projeto.
  import { chamar } from '../../api';
  import type { DadosOrcamento } from '../../gerado/api';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario, recusar } from '$lib/kit/formulario.svelte';
  import EscolherCliente from './EscolherCliente.svelte';

  let { aberto = $bindable(false), cliente = null, projeto = null }: { aberto?: boolean; cliente?: number | null; projeto?: number | null } = $props();
  let parceiro = $state(0);
  let titulo = $state('');

  // ao abrir: o cliente travado (da ficha) ou o do projeto, com o título do projeto
  $effect(() => {
    if (!aberto) return;
    form.limpar();
    parceiro = cliente ?? 0;
    titulo = '';
    if (projeto)
      chamar('projeto_ver', { id: projeto }).then((p) => {
        parceiro = p.resumo.dados.parceiro_id;
        titulo = p.resumo.dados.titulo;
      });
  });

  const form = new Formulario(async () => {
    if (!parceiro) recusar('parceiro_id', 'Escolha o cliente');
    const dados: DadosOrcamento = { ...(await chamar('orcamento_novo')), parceiro_id: parceiro, titulo };
    const r = await chamar('orcamento_salvar', { id: null, dados });
    if (projeto) await chamar('projeto_ligar', { id: projeto, tipo: 'orcamento', alvo_id: r.id });
    toast.ok(`Orçamento ${r.codigo} criado`);
    aberto = false;
    ir(`/orcamentos/${r.id}`);
  });
</script>

<FormModal bind:aberto titulo="Novo orçamento" {form} rotulo="Criar o orçamento" rotuloSalvando="Criando…">
  <EscolherCliente bind:valor={parceiro} travado={!!cliente || !!projeto} erro={form.de('parceiro_id', 'Escolha o cliente')} />
  <Campo rotulo="Título" obrigatorio erro={form.de('titulo', 'Dê um título ao orçamento')} classe="inteiro">
    <input class="input" bind:value={titulo} placeholder="Ex.: Inspeção NR-13 das caldeiras" />
  </Campo>
  <p class="inteiro t-legenda text-texto-3">As opções, os itens e o preço você monta na ficha do orçamento, que abre a seguir.</p>
</FormModal>
