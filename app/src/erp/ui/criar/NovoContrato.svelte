<script lang="ts">
  // "Novo contrato" na janela curta (F6-R04): o mínimo que o servidor pede para guardar o rascunho.
  // Recorrente: início, fim, valor e período. Avulso: início e o valor (vira a parcela única, que dá
  // para dividir na ficha). O escopo, o reajuste, as retenções e o resto se completam na ficha do
  // contrato, que abre depois de criar. O caminho mais comum continua sendo o "Gerar contrato" do
  // orçamento aceito, que já vem preenchido.
  import { chamar } from '../../api';
  import type { DadosContrato, TipoContrato } from '../../gerado/api';
  import { hojeISO, paraDecimal } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import CampoValor from '$lib/ui/CampoValor.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario, recusar } from '$lib/kit/formulario.svelte';
  import { PERIODOS, somarMeses, TIPOS } from '../../telas/contrato/comum';
  import EscolherCliente from './EscolherCliente.svelte';

  let { aberto = $bindable(false), cliente = null }: { aberto?: boolean; cliente?: number | null } = $props();
  let parceiro = $state(0);
  let titulo = $state('');
  let tipo = $state<TipoContrato>('recorrente');
  let inicio = $state(hojeISO());
  let fim = $state(somarMeses(hojeISO(), 12));
  let valor = $state<string | null>(null);
  let periodo = $state(1);

  $effect(() => {
    if (!aberto) return;
    form.limpar();
    parceiro = cliente ?? 0;
    [titulo, tipo, inicio, fim, valor, periodo] = ['', 'recorrente', hojeISO(), somarMeses(hojeISO(), 12), null, 1];
  });

  /** Os dados do rascunho: os padrões do servidor com o que a janela pediu. */
  async function dados(): Promise<DadosContrato> {
    const d: DadosContrato = { ...(await chamar('contrato_novo')), parceiro_id: parceiro, titulo, tipo, inicio };
    if (tipo === 'recorrente') return { ...d, fim, valor_periodo: paraDecimal(valor ?? ''), periodicidade_meses: periodo };
    return { ...d, parcelas_avulsas: [{ descricao: 'Parcela única', valor: paraDecimal(valor ?? '') ?? '0', vencimento: inicio }] };
  }

  const form = new Formulario(async () => {
    if (!parceiro) recusar('parceiro_id', 'Escolha o cliente');
    const r = await chamar('contrato_salvar', { id: null, dados: await dados() });
    toast.ok(`Contrato ${r.codigo} criado`);
    aberto = false;
    ir(`/contratos/${r.id}`);
  });
</script>

<FormModal bind:aberto titulo="Novo contrato" {form} rotulo="Criar o contrato" rotuloSalvando="Criando…">
  <EscolherCliente bind:valor={parceiro} travado={!!cliente} erro={form.de('parceiro_id', 'Escolha o cliente')} />
  <Campo rotulo="Título" obrigatorio erro={form.de('titulo', 'Dê um título ao contrato')} classe="inteiro">
    <input class="input" bind:value={titulo} placeholder="Ex.: PMOC da fábrica" />
  </Campo>
  <Campo rotulo="Tipo" classe="inteiro">
    <select class="input" bind:value={tipo}>{#each Object.entries(TIPOS) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
  </Campo>
  <Campo rotulo="Início" obrigatorio erro={form.de('inicio', 'Informe o início')}><input class="input" type="date" bind:value={inicio} /></Campo>
  {#if tipo === 'recorrente'}
    <Campo rotulo="Fim da vigência" obrigatorio erro={form.de('fim', 'Informe o fim, depois do início')}><input class="input" type="date" bind:value={fim} /></Campo>
    <Campo rotulo="Período">
      <select class="input" bind:value={periodo}>{#each PERIODOS as [m, r] (m)}<option value={m}>{r}</option>{/each}</select>
    </Campo>
    <Campo rotulo="Valor de cada período" obrigatorio erro={form.de('valor_periodo', 'Informe o valor')}><CampoValor bind:valor /></Campo>
  {:else}
    <Campo rotulo="Valor total" obrigatorio erro={form.de('parcelas_avulsas', 'Informe o valor')} dica="vira a parcela única; dá para dividir na ficha">
      <CampoValor bind:valor />
    </Campo>
  {/if}
</FormModal>
