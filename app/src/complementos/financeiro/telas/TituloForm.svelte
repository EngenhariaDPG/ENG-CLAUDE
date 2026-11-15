<script lang="ts">
  // Lançar ou editar um título. O lançado à mão e ainda sem baixa muda tudo; o que veio do ERP (ou já
  // tem baixa) só muda a categoria, a nota fiscal e as observações — o resto muda pelo ERP.
  import type { Categoria, DadosTitulo, Titulo } from '../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { hojeISO } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import { chamar, contexto, tratar } from '../contexto';

  let {
    aberto = $bindable(false),
    tipo,
    titulo,
    onsalvo,
  }: { aberto?: boolean; tipo: 'receber' | 'pagar'; titulo: Titulo | null; onsalvo: () => void } = $props();

  let d = $state<DadosTitulo>(vazio());
  let categorias = $state<Categoria[]>([]);
  const livre = $derived(!titulo || (!titulo.origem && titulo.status === 'aberto'));

  function vazio(): DadosTitulo {
    return {
      tipo, pessoa: '', pessoa_documento: null, descricao: '', categoria_id: null, competencia: null, vencimento: hojeISO(),
      valor: '', retencoes: '0', documento_fiscal: null, observacoes: null,
    };
  }
  $effect(() => {
    if (!aberto) return;
    form.limpar();
    d = titulo
      ? {
          tipo, pessoa: titulo.pessoa, pessoa_documento: titulo.pessoa_documento, descricao: titulo.descricao, categoria_id: titulo.categoria_id,
          competencia: titulo.competencia, vencimento: titulo.vencimento, valor: titulo.valor, retencoes: titulo.retencoes,
          documento_fiscal: titulo.documento_fiscal, observacoes: titulo.observacoes,
        }
      : vazio();
    chamar('fin_categorias')
      .then((c) => (categorias = c.filter((x) => x.tipo === (tipo === 'receber' ? 'receita' : 'despesa'))))
      .catch((e) => contexto().tratarErro(e));
  });

  const form = new Formulario(async () => {
    await chamar('fin_titulo_salvar', { id: titulo?.id ?? null, dados: $state.snapshot(d) });
    contexto().ok(titulo ? 'Título salvo' : 'Título lançado');
    aberto = false;
    onsalvo();
  }, tratar);
</script>

<FormModal bind:aberto titulo={titulo ? `Editar ${titulo.codigo}` : tipo === 'receber' ? 'Nova conta a receber' : 'Nova conta a pagar'} {form}>
  {#if !livre}<p class="inteiro text-[12px] text-texto-2">{titulo?.origem ? 'Veio do ERP: valor, vencimento e cliente mudam por lá.' : 'Já tem baixa: só a categoria, a nota e as observações mudam.'}</p>{/if}
  <Campo rotulo={tipo === 'receber' ? 'Cliente' : 'Fornecedor'} obrigatorio erro={form.de('pessoa', 'Informe quem')}><input class="input" disabled={!livre} bind:value={d.pessoa} /></Campo>
  <Campo rotulo="CNPJ ou CPF"><input class="input" disabled={!livre} value={d.pessoa_documento ?? ''} oninput={(e) => (d.pessoa_documento = e.currentTarget.value || null)} /></Campo>
  <Campo rotulo="Descrição" obrigatorio classe="inteiro" erro={form.de('descricao', 'Diga o que é')}><input class="input" disabled={!livre} bind:value={d.descricao} /></Campo>
  <Campo rotulo="Vencimento" obrigatorio erro={form.de('vencimento', 'Informe o vencimento')}><input class="input" type="date" disabled={!livre} value={d.vencimento ?? ''} onchange={(e) => (d.vencimento = e.currentTarget.value || null)} /></Campo>
  <Campo rotulo="Categoria">
    <select class="input" value={d.categoria_id ? String(d.categoria_id) : ''} onchange={(e) => (d.categoria_id = e.currentTarget.value ? Number(e.currentTarget.value) : null)}>
      <option value="">—</option>
      {#each categorias as c (c.id)}<option value={String(c.id)}>{c.nome}</option>{/each}
    </select>
  </Campo>
  <Campo rotulo="Valor" obrigatorio erro={form.de('valor', 'Maior que zero')}><input class="input num" inputmode="decimal" disabled={!livre} bind:value={d.valor} /></Campo>
  {#if tipo === 'receber'}<Campo rotulo="Retido na nota" dica="ISS, INSS, IR… que o cliente retém" erro={form.de('retencoes', 'Entre zero e o valor')}><input class="input num" inputmode="decimal" disabled={!livre} bind:value={d.retencoes} /></Campo>{/if}
  <Campo rotulo="Nota fiscal"><input class="input" value={d.documento_fiscal ?? ''} oninput={(e) => (d.documento_fiscal = e.currentTarget.value || null)} placeholder="Nº da nota emitida" /></Campo>
  <Campo rotulo="Observações" classe="inteiro"><textarea class="input" rows="2" value={d.observacoes ?? ''} oninput={(e) => (d.observacoes = e.currentTarget.value || null)}></textarea></Campo>
</FormModal>
