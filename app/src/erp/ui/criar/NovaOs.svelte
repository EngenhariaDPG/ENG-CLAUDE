<script lang="ts">
  // "Nova OS" na janela curta (F6-R04): o cliente, o título e quando. O checklist, o local, o
  // responsável e o resto se completam na ficha da OS, que abre depois de criar. De dentro de um
  // projeto, o cliente vem dele e a OS fica ligada ao projeto.
  import { chamar } from '../../api';
  import type { DadosOs } from '../../gerado/api';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario, recusar } from '$lib/kit/formulario.svelte';
  import EscolherCliente from './EscolherCliente.svelte';

  let { aberto = $bindable(false), cliente = null, projeto = null }: { aberto?: boolean; cliente?: number | null; projeto?: number | null } = $props();
  let parceiro = $state(0);
  let titulo = $state('');
  let quando = $state('');

  $effect(() => {
    if (!aberto) return;
    form.limpar();
    parceiro = cliente ?? 0;
    titulo = '';
    quando = '';
    if (projeto) chamar('projeto_ver', { id: projeto }).then((p) => (parceiro = p.resumo.dados.parceiro_id));
  });

  const form = new Formulario(async () => {
    if (!parceiro) recusar('parceiro_id', 'Escolha o cliente');
    const dados: DadosOs = { ...(await chamar('os_nova')), parceiro_id: parceiro, titulo, data_prevista: quando || null };
    const r = await chamar('os_salvar', { id: null, dados });
    if (projeto) await chamar('projeto_ligar', { id: projeto, tipo: 'os', alvo_id: r.id });
    toast.ok(`OS ${r.codigo} criada`);
    aberto = false;
    ir(`/os/${r.id}`);
  });
</script>

<FormModal bind:aberto titulo="Nova OS" {form} rotulo="Criar a OS" rotuloSalvando="Criando…">
  <EscolherCliente bind:valor={parceiro} travado={!!cliente || !!projeto} erro={form.de('parceiro_id', 'Escolha o cliente')} />
  <Campo rotulo="Título" obrigatorio erro={form.de('titulo', 'Dê um título à OS')} classe="inteiro">
    <input class="input" bind:value={titulo} placeholder="Ex.: Visita mensal do PMOC" />
  </Campo>
  <Campo rotulo="Quando" dica="opcional: dá para marcar depois">
    <input class="input" type="date" bind:value={quando} />
  </Campo>
</FormModal>
