<script lang="ts">
  // Lançar ou editar um título. O lançado à mão e ainda sem baixa muda tudo; o que veio do ERP (ou já
  // tem baixa) só muda a categoria, a nota fiscal e as observações — o resto muda pelo ERP. A receber
  // lançado à mão calcula o que o cliente retém pelas regras de retenção do mês (Financeiro 1.1).
  import type { Categoria, DadosTitulo, RetencaoCalculada, Titulo } from '../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { hojeISO } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import { RETENCOES } from '../comum';
  import { chamar, contexto, tratar } from '../contexto';

  let {
    aberto = $bindable(false),
    tipo,
    titulo,
    onsalvo,
  }: { aberto?: boolean; tipo: 'receber' | 'pagar'; titulo: Titulo | null; onsalvo: () => void } = $props();

  let d = $state<DadosTitulo>(vazio());
  let categorias = $state<Categoria[]>([]);
  let quais = $state<string[]>(['iss']);
  let calculo = $state<RetencaoCalculada[] | null>(null);
  const livre = $derived(!titulo || (!titulo.origem && titulo.status === 'aberto'));

  function vazio(): DadosTitulo {
    return {
      tipo, pessoa: '', pessoa_documento: null, descricao: '', categoria_id: null, competencia: null, vencimento: hojeISO(),
      valor: '', retencoes: '0', retencoes_detalhe: null, documento_fiscal: null, observacoes: null,
    };
  }
  $effect(() => {
    if (!aberto) return;
    form.limpar();
    calculo = null;
    d = titulo
      ? {
          tipo, pessoa: titulo.pessoa, pessoa_documento: titulo.pessoa_documento, descricao: titulo.descricao, categoria_id: titulo.categoria_id,
          competencia: titulo.competencia, vencimento: titulo.vencimento, valor: titulo.valor, retencoes: titulo.retencoes,
          retencoes_detalhe: titulo.retencoes_detalhe, documento_fiscal: titulo.documento_fiscal, observacoes: titulo.observacoes,
        }
      : vazio();
    chamar('fin_categorias')
      .then((c) => (categorias = c.filter((x) => x.tipo === (tipo === 'receber' ? 'receita' : 'despesa'))))
      .catch((e) => contexto().tratarErro(e));
  });

  /** Calcula as retenções escolhidas pelas regras que valem no mês da nota. */
  async function calcularRetencoes() {
    try {
      const r = await chamar('fin_retencoes_calcular', { valor: d.valor || '0', competencia: d.competencia ?? d.vencimento, quais: $state.snapshot(quais) });
      d.retencoes = r.total;
      d.retencoes_detalhe = Object.keys(r.detalhe).length ? r.detalhe : null;
      calculo = r.itens;
    } catch (e) {
      contexto().tratarErro(e);
    }
  }
  function marcar(c: string, sim: boolean) {
    quais = sim ? [...quais, c] : quais.filter((x) => x !== c);
  }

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
  {#if tipo === 'receber'}
    <Campo rotulo="Retido na nota" dica="ISS, INSS, IR… que o cliente retém" erro={form.de('retencoes', 'Entre zero e o valor')}>
      <input class="input num" inputmode="decimal" disabled={!livre} value={d.retencoes} oninput={(e) => { d.retencoes = e.currentTarget.value; d.retencoes_detalhe = null; calculo = null; }} />
    </Campo>
    {#if livre}
      <div class="inteiro flex flex-wrap items-center gap-3 text-[12px]">
        <span class="text-texto-2">Calcular o que o cliente retém:</span>
        {#each RETENCOES as [c, r] (c)}<label class="flex items-center gap-1"><input type="checkbox" checked={quais.includes(c)} onchange={(e) => marcar(c, e.currentTarget.checked)} /> {r}</label>{/each}
        <button type="button" class="btn btn-sm" onclick={calcularRetencoes}>Calcular</button>
      </div>
      {#if calculo}
        <p class="inteiro text-[12px] text-texto-2">{calculo.map((i) => `${i.nome}: ${i.nota ?? `R$ ${Number(i.valor).toLocaleString('pt-BR', { minimumFractionDigits: 2 })}`}`).join(' · ')}</p>
      {/if}
    {/if}
  {/if}
  <Campo rotulo="Nota fiscal"><input class="input" value={d.documento_fiscal ?? ''} oninput={(e) => (d.documento_fiscal = e.currentTarget.value || null)} placeholder="Nº da nota emitida" /></Campo>
  <Campo rotulo="Observações" classe="inteiro"><textarea class="input" rows="2" value={d.observacoes ?? ''} oninput={(e) => (d.observacoes = e.currentTarget.value || null)}></textarea></Campo>
</FormModal>
