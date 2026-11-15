<script lang="ts">
  // A receita (e a folha, para o fator R) dos meses de antes de usar o programa: o Simples olha a
  // receita dos 12 meses anteriores para escolher a faixa. Cadastre só os meses que o programa não
  // tem (os de antes de lançar as notas aqui); um mês com nota aqui e receita anterior soma as duas.
  import type { TabelasFiscais } from '../../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { mesExtenso, moeda } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import { diaUm, mesPassado } from '../../comum';
  import { chamar, contexto, tratar } from '../../contexto';

  let { tabelas = $bindable() }: { tabelas: TabelasFiscais } = $props();
  let editando = $state<{ mes: string; receita: string; folha: string } | null>(null);

  const form = new Formulario(async () => {
    if (!editando) return;
    tabelas = await chamar('fin_receita_anterior_salvar', { dados: { mes: diaUm(editando.mes), receita: editando.receita || '0', folha: editando.folha || '0' } });
    contexto().ok('Mês salvo');
    editando = null;
  }, tratar);
</script>

<div class="flex justify-end"><button class="btn btn-primario" onclick={() => (editando = { mes: mesPassado(), receita: '', folha: '' })}>Informar um mês</button></div>
<section class="card">
  <table class="tabela">
    <thead><tr><th>Mês</th><th class="text-right">Receita bruta</th><th class="text-right">Folha (pró-labore, salários, encargos)</th><th></th></tr></thead>
    <tbody>
      {#each tabelas.receitas_anteriores as r (r.mes)}
        <tr>
          <td>{mesExtenso(r.mes.slice(0, 7)).replace(/^./, (c) => c.toUpperCase())}</td>
          <td class="num text-right">{moeda(r.receita)}</td>
          <td class="num text-right">{moeda(r.folha)}</td>
          <td class="text-right"><button class="btn btn-sm" onclick={() => (editando = { mes: r.mes.slice(0, 7), receita: r.receita, folha: r.folha })}>Editar</button></td>
        </tr>
      {:else}
        <tr><td colspan="4" class="py-4 text-center text-[13px] text-texto-3">Informe a receita dos 12 meses antes de começar a usar o programa (está nos DAS ou com o contador).</td></tr>
      {/each}
    </tbody>
  </table>
</section>

{#if editando}
  <FormModal bind:aberto={() => editando !== null, (v) => { if (!v) editando = null; }} titulo="Receita de um mês anterior" {form} largura="max-w-md">
    <Campo rotulo="Mês" obrigatorio erro={form.de('mes', 'Informe o mês')}><input class="input" type="month" bind:value={editando.mes} /></Campo>
    <Campo rotulo="Receita bruta (R$)" erro={form.de('receita', 'Não negativo')}><input class="input num" inputmode="decimal" bind:value={editando.receita} /></Campo>
    <Campo rotulo="Folha (R$)" dica="Para o fator R" erro={form.de('folha', 'Não negativo')}><input class="input num" inputmode="decimal" bind:value={editando.folha} /></Campo>
  </FormModal>
{/if}
