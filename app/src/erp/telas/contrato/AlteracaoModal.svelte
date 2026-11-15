<script lang="ts">
  // As mudanças do contrato ativo: aditivo (valor do período, valor a mais, prazo, escopo), reajuste
  // pelo índice e renovação. As regras e o que acontece com as parcelas ficam no servidor
  // (`eng-erp-contrato`: `alteracao` e `mudancas`); aqui só o formulário.
  import { abrirLink, chamar } from '../../api';
  import type { ContratoCompleto, IndiceReajuste, ItemContrato } from '../../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, hojeISO, moeda } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Escopo from './Escopo.svelte';
  import { CALCULADORA_BC, INDICES, porPeriodo, somarMeses, type TipoMudanca } from './comum';

  let {
    aberto = $bindable(false),
    tipo,
    c,
    onfeito,
  }: { aberto?: boolean; tipo: TipoMudanca; c: ContratoCompleto; onfeito: (c: ContratoCompleto) => void } = $props();

  // aditivo: o que muda (cada caixa liga um pedaço do formulário)
  let descricao = $state('');
  let aPartir = $state(hojeISO());
  let mudaValor = $state(false);
  let novoValor = $state('');
  let mudaExtra = $state(false);
  let extra = $state('');
  let vencExtra = $state('');
  let mudaFim = $state(false);
  let novoFim = $state('');
  let mudaEscopo = $state(false);
  let itens = $state<ItemContrato[]>([]);
  // reajuste e renovação
  let indice = $state<IndiceReajuste>('ipca');
  let percentual = $state('');
  let comReajuste = $state(false);
  let obs = $state('');

  const recorrente = $derived(c.dados.tipo === 'recorrente');
  const titulo = $derived(tipo === 'aditivo' ? 'Aditivo' : tipo === 'reajuste' ? 'Reajuste pelo índice' : 'Renovar o contrato');

  // ao abrir: começa do contrato como está
  $effect(() => {
    if (!aberto) return;
    form.limpar();
    descricao = obs = percentual = extra = vencExtra = '';
    mudaValor = mudaExtra = mudaFim = mudaEscopo = comReajuste = false;
    novoValor = c.dados.valor_periodo ?? '';
    novoFim = c.dados.fim ?? '';
    itens = $state.snapshot(c.dados.itens);
    indice = c.dados.indice_reajuste === 'nenhum' ? 'ipca' : c.dados.indice_reajuste;
    aPartir = tipo === 'reajuste' ? (c.dados.proximo_reajuste ?? hojeISO()) : hojeISO();
    if (tipo === 'renovacao' && c.dados.fim) novoFim = somarMeses(c.dados.fim, 12);
  });

  /** O valor do período depois do % (só para mostrar; a conta que vale é a do servidor). */
  const reajustado = $derived.by(() => {
    const p = Number(String(percentual).replace(',', '.'));
    const v = Number(c.dados.valor_periodo ?? 0);
    return Number.isFinite(p) && percentual !== '' ? Math.round(v * (1 + p / 100) * 100) / 100 : null;
  });
  const pct = (s: string) => (s === '' ? null : s.replace(',', '.'));

  const form = new Formulario(async () => {
    let r: ContratoCompleto;
    if (tipo === 'aditivo') {
      r = await chamar('contrato_aditivo', {
        id: c.id,
        aditivo: {
          descricao, data: null, a_partir_de: aPartir || null,
          novo_valor_periodo: mudaValor ? novoValor || null : null,
          valor_adicional: mudaExtra ? extra || null : null,
          vencimento_adicional: mudaExtra ? vencExtra || null : null,
          novo_fim: mudaFim ? novoFim || null : null,
          itens: mudaEscopo ? itens : null,
        },
      });
    } else if (tipo === 'reajuste') {
      r = await chamar('contrato_reajustar', { id: c.id, reajuste: { indice, percentual: pct(percentual) ?? '', a_partir_de: aPartir || null, obs: obs || null } });
    } else {
      r = await chamar('contrato_renovar', { id: c.id, renovacao: { novo_fim: novoFim || null, reajuste: comReajuste ? pct(percentual) : null, obs: obs || null } });
    }
    toast.ok(tipo === 'aditivo' ? 'Aditivo registrado' : tipo === 'reajuste' ? 'Reajuste aplicado' : 'Contrato renovado');
    aberto = false;
    onfeito(r);
  });
</script>

<FormModal bind:aberto {titulo} {form} largura={tipo === 'aditivo' ? 'max-w-3xl' : 'max-w-xl'} rotulo={tipo === 'aditivo' ? 'Registrar o aditivo' : tipo === 'reajuste' ? 'Aplicar o reajuste' : 'Renovar'}>
  {#if tipo === 'aditivo'}
    <Campo rotulo="O que foi combinado e por quê" obrigatorio classe="inteiro" erro={form.de('descricao', 'Diga o que muda (e marque abaixo o que muda)')}>
      <textarea class="input" rows="2" bind:value={descricao} placeholder="Inclusão de dois aparelhos no PMOC a pedido do cliente"></textarea>
    </Campo>
    {#if recorrente}
      <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={mudaValor} /> Muda o valor {porPeriodo(c.dados.periodicidade_meses)} (hoje {moeda(c.dados.valor_periodo)})</label>
      {#if mudaValor}
        <Campo rotulo="Valor novo" erro={form.de('novo_valor_periodo', 'Valor inválido')}><input class="input num" inputmode="decimal" bind:value={novoValor} /></Campo>
        <Campo rotulo="A partir de" dica="As parcelas desse mês em diante mudam"><input class="input" type="date" bind:value={aPartir} /></Campo>
      {/if}
    {/if}
    <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={mudaExtra} /> Cobra um valor a mais (serviço extra), numa parcela própria</label>
    {#if mudaExtra}
      <Campo rotulo="Valor a mais" erro={form.de('valor_adicional', 'Maior que zero')}><input class="input num" inputmode="decimal" bind:value={extra} /></Campo>
      <Campo rotulo="Vencimento" dica="Vazio = sem data ainda"><input class="input" type="date" bind:value={vencExtra} /></Campo>
    {/if}
    <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={mudaFim} /> Muda o fim da vigência (hoje {c.dados.fim ? dataBr(c.dados.fim) : 'sem fim'})</label>
    {#if mudaFim}
      <Campo rotulo="Fim novo" erro={form.de('novo_fim', 'Entre o início e dez anos depois')} dica={recorrente ? 'Mais tarde gera as parcelas que faltam; mais cedo cancela as que sobram' : ''}><input class="input" type="date" bind:value={novoFim} /></Campo>
    {/if}
    <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={mudaEscopo} /> Muda o escopo (os serviços)</label>
    {#if mudaEscopo}<div class="inteiro card"><Escopo bind:itens editavel /></div>{/if}
  {:else if tipo === 'reajuste'}
    <Campo rotulo="Índice"><select class="input" bind:value={indice}>{#each Object.entries(INDICES).filter(([k]) => k !== 'nenhum') as [k, r] (k)}<option value={k}>{r}</option>{/each}</select></Campo>
    <Campo rotulo="Acumulado em 12 meses (%)" obrigatorio erro={form.de('percentual', 'Entre -50% e 50%')}>
      <input class="input num" inputmode="decimal" bind:value={percentual} placeholder="4,68" />
    </Campo>
    <Campo rotulo="A partir de" dica="A data-base do contrato"><input class="input" type="date" bind:value={aPartir} /></Campo>
    <div class="text-[13px]">
      {#if reajustado !== null}<span class="text-texto-2">{moeda(c.dados.valor_periodo)} → <b>{moeda(reajustado)}</b> {porPeriodo(c.dados.periodicidade_meses)}</span>{/if}
    </div>
    <p class="inteiro text-[12px] text-texto-2">
      Consulte o índice acumulado dos 12 meses antes da data-base na
      <button type="button" class="link" onclick={() => abrirLink(CALCULADORA_BC)}>Calculadora do Cidadão (Banco Central)</button>.
    </p>
    <Campo rotulo="Observação" classe="inteiro"><input class="input" bind:value={obs} placeholder="IPCA de out/2026 a set/2027" /></Campo>
  {:else}
    <Campo rotulo="Novo fim" erro={form.de('novo_fim', 'Depois do fim atual (até cinco anos)')} dica={`Hoje termina em ${c.dados.fim ? dataBr(c.dados.fim) : '—'}`}><input class="input" type="date" bind:value={novoFim} /></Campo>
    <div></div>
    <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={comReajuste} /> Reajustar o valor no período novo</label>
    {#if comReajuste}
      <Campo rotulo="Reajuste (%)" erro={form.de('reajuste', 'Entre -50% e 50%')}><input class="input num" inputmode="decimal" bind:value={percentual} placeholder="4,68" /></Campo>
      <div class="self-end pb-2 text-[13px] text-texto-2">{#if reajustado !== null}{moeda(c.dados.valor_periodo)} → <b>{moeda(reajustado)}</b>{/if}</div>
    {/if}
    <p class="inteiro text-[12px] text-texto-2">As parcelas do período novo são geradas agora, pelo valor {comReajuste ? 'reajustado' : 'de hoje'}.</p>
    <Campo rotulo="Observação" classe="inteiro"><input class="input" bind:value={obs} /></Campo>
  {/if}
</FormModal>
