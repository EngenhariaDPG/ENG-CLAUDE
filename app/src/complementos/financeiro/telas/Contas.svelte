<script lang="ts">
  // As contas bancárias e o caixa: o saldo de partida num dia e o saldo de agora (com as baixas desde
  // então). A conta padrão vem escolhida na baixa. Arquivar tira da lista (o histórico fica).
  import { onMount } from 'svelte';
  import type { Conta, DadosConta } from '../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, hojeISO, moeda } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { chamar, contexto, executar, tratar } from '../contexto';

  let lista = $state<Conta[] | null>(null);
  let editando = $state<{ id: number | null; d: DadosConta } | null>(null);

  onMount(async () => {
    try {
      lista = await chamar('fin_contas');
    } catch (e) {
      contexto().tratarErro(e);
    }
  });
  function nova() {
    editando = { id: null, d: { nome: '', tipo: 'banco', banco: null, agencia: null, numero: null, saldo_inicial: '0', saldo_em: hojeISO(), padrao: !lista?.length } };
  }
  function editar(c: Conta) {
    editando = { id: c.id, d: { nome: c.nome, tipo: c.tipo, banco: c.banco, agencia: c.agencia, numero: c.numero, saldo_inicial: c.saldo_inicial, saldo_em: c.saldo_em, padrao: c.padrao } };
  }
  async function arquivar(c: Conta) {
    if ((await executar('fin_conta_arquivar', { id: c.id }, 'Conta arquivada')) !== null) lista = await chamar('fin_contas');
  }
  const form = new Formulario(async () => {
    if (!editando) return;
    lista = await chamar('fin_conta_salvar', { id: editando.id, dados: $state.snapshot(editando.d) });
    contexto().ok('Conta salva');
    editando = null;
  }, tratar);
</script>

<div class="flex justify-end"><button class="btn btn-primario" onclick={nova}>Nova conta</button></div>
<section class="card">
  {#if !lista}
    <Carregando />
  {:else}
    <table class="tabela">
      <thead><tr><th>Conta</th><th>Banco</th><th class="text-right">Saldo de partida</th><th class="text-right">Saldo agora</th><th></th></tr></thead>
      <tbody>
        {#each lista as c (c.id)}
          <tr>
            <td class="font-medium">{c.nome}{#if c.padrao}<span class="ml-1 text-[11px] text-texto-3">padrão</span>{/if}</td>
            <td class="text-[12px]">{c.tipo === 'caixa' ? 'Caixa' : [c.banco, c.agencia, c.numero].filter(Boolean).join(' · ')}</td>
            <td class="num text-right text-[12px]">{moeda(c.saldo_inicial)} em {dataBr(c.saldo_em)}</td>
            <td class="num text-right font-medium {Number(c.saldo) < 0 ? 'text-perigo' : ''}">{moeda(c.saldo)}</td>
            <td class="text-right whitespace-nowrap"><button class="btn btn-sm" onclick={() => editar(c)}>Editar</button> <button class="btn btn-fantasma btn-sm" onclick={() => arquivar(c)}>Arquivar</button></td>
          </tr>
        {:else}
          <tr><td colspan="5" class="py-4 text-center text-[13px] text-texto-3">Nenhuma conta. Cadastre o banco e o caixa com o saldo de hoje.</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

{#if editando}
  <FormModal bind:aberto={() => editando !== null, (v) => { if (!v) editando = null; }} titulo={editando.id ? 'Editar conta' : 'Nova conta'} {form}>
    <Campo rotulo="Nome" obrigatorio erro={form.de('nome', 'Dê um nome')}><input class="input" bind:value={editando.d.nome} placeholder="Banco do Brasil PJ" /></Campo>
    <Campo rotulo="Tipo"><select class="input" bind:value={editando.d.tipo}><option value="banco">Banco</option><option value="caixa">Caixa</option></select></Campo>
    {#if editando.d.tipo === 'banco'}
      <Campo rotulo="Banco"><input class="input" value={editando.d.banco ?? ''} oninput={(e) => editando && (editando.d.banco = e.currentTarget.value || null)} /></Campo>
      <Campo rotulo="Agência e conta"><div class="flex gap-2"><input class="input w-24" value={editando.d.agencia ?? ''} oninput={(e) => editando && (editando.d.agencia = e.currentTarget.value || null)} aria-label="Agência" /><input class="input" value={editando.d.numero ?? ''} oninput={(e) => editando && (editando.d.numero = e.currentTarget.value || null)} aria-label="Conta" /></div></Campo>
    {/if}
    <Campo rotulo="Saldo de partida"><input class="input num" inputmode="decimal" bind:value={editando.d.saldo_inicial} /></Campo>
    <Campo rotulo="No dia"><input class="input" type="date" value={editando.d.saldo_em ?? ''} onchange={(e) => editando && (editando.d.saldo_em = e.currentTarget.value || null)} /></Campo>
    <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={editando.d.padrao} /> Conta padrão (vem escolhida na baixa)</label>
  </FormModal>
{/if}
