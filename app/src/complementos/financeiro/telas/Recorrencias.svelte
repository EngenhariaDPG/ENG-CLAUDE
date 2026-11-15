<script lang="ts">
  // As despesas fixas (aluguel, contador, internet): cada uma gera o título a pagar do mês sozinha,
  // até 30 dias antes do vencimento. Arquivar para de gerar (os títulos já gerados ficam).
  import { onMount } from 'svelte';
  import type { Categoria, DadosRecorrencia, Recorrencia } from '../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, hojeISO, moeda } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { chamar, contexto, executar, tratar } from '../contexto';

  let lista = $state<Recorrencia[] | null>(null);
  let categorias = $state<Categoria[]>([]);
  let editando = $state<{ id: number | null; d: DadosRecorrencia } | null>(null);

  onMount(async () => {
    try {
      [lista, categorias] = await Promise.all([chamar('fin_recorrencias'), chamar('fin_categorias')]);
      categorias = categorias.filter((c) => c.tipo === 'despesa');
    } catch (e) {
      contexto().tratarErro(e);
    }
  });
  const nome = (id: number | null) => categorias.find((c) => c.id === id)?.nome ?? '—';
  function nova() {
    editando = { id: null, d: { descricao: '', pessoa: null, categoria_id: null, valor: '', dia_vencimento: 10, inicio: hojeISO(), fim: null } };
  }
  function editar(r: Recorrencia) {
    editando = { id: r.id, d: { descricao: r.descricao, pessoa: r.pessoa, categoria_id: r.categoria_id, valor: r.valor, dia_vencimento: r.dia_vencimento, inicio: r.inicio, fim: r.fim } };
  }
  async function arquivar(r: Recorrencia) {
    if ((await executar('fin_recorrencia_arquivar', { id: r.id }, 'Despesa fixa arquivada')) !== null) lista = await chamar('fin_recorrencias');
  }
  const form = new Formulario(async () => {
    if (!editando) return;
    lista = await chamar('fin_recorrencia_salvar', { id: editando.id, dados: $state.snapshot(editando.d) });
    contexto().ok('Despesa fixa salva: os títulos do mês já estão em A pagar');
    editando = null;
  }, tratar);
</script>

<div class="flex justify-end"><button class="btn btn-primario" onclick={nova}>Nova despesa fixa</button></div>
<section class="card">
  {#if !lista}
    <Carregando />
  {:else}
    <table class="tabela">
      <thead><tr><th>Despesa</th><th>Categoria</th><th class="text-right">Valor</th><th>Vence</th><th>Desde</th><th></th></tr></thead>
      <tbody>
        {#each lista as r (r.id)}
          <tr>
            <td class="font-medium">{r.descricao}{#if r.pessoa}<span class="ml-1 text-[11px] text-texto-3">{r.pessoa}</span>{/if}</td>
            <td class="text-[12px]">{nome(r.categoria_id)}</td>
            <td class="num text-right">{moeda(r.valor)}</td>
            <td class="text-[12px]">todo dia {r.dia_vencimento}</td>
            <td class="text-[12px]">{dataBr(r.inicio)}{r.fim ? ` a ${dataBr(r.fim)}` : ''}</td>
            <td class="text-right whitespace-nowrap"><button class="btn btn-sm" onclick={() => editar(r)}>Editar</button> <button class="btn btn-fantasma btn-sm" onclick={() => arquivar(r)}>Arquivar</button></td>
          </tr>
        {:else}
          <tr><td colspan="6" class="py-4 text-center text-[13px] text-texto-3">Nenhuma despesa fixa.</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

{#if editando}
  <FormModal bind:aberto={() => editando !== null, (v) => { if (!v) editando = null; }} titulo={editando.id ? 'Editar despesa fixa' : 'Nova despesa fixa'} {form}>
    <Campo rotulo="O que é" obrigatorio classe="inteiro" erro={form.de('descricao', 'Diga o que é')}><input class="input" bind:value={editando.d.descricao} placeholder="Aluguel da sala" /></Campo>
    <Campo rotulo="A quem"><input class="input" value={editando.d.pessoa ?? ''} oninput={(e) => editando && (editando.d.pessoa = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="Categoria"><select class="input" value={editando.d.categoria_id ? String(editando.d.categoria_id) : ''} onchange={(e) => editando && (editando.d.categoria_id = e.currentTarget.value ? Number(e.currentTarget.value) : null)}><option value="">—</option>{#each categorias as c (c.id)}<option value={String(c.id)}>{c.nome}</option>{/each}</select></Campo>
    <Campo rotulo="Valor do mês" obrigatorio erro={form.de('valor', 'Maior que zero')}><input class="input num" inputmode="decimal" bind:value={editando.d.valor} /></Campo>
    <Campo rotulo="Dia do vencimento" erro={form.de('dia_vencimento', 'De 1 a 31')}><input class="input" type="number" min="1" max="31" bind:value={editando.d.dia_vencimento} /></Campo>
    <Campo rotulo="Primeiro mês" obrigatorio erro={form.de('inicio', 'Informe')}><input class="input" type="date" value={editando.d.inicio ?? ''} onchange={(e) => editando && (editando.d.inicio = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="Último mês" dica="Vazio = sem fim" erro={form.de('fim', 'Depois do primeiro')}><input class="input" type="date" value={editando.d.fim ?? ''} onchange={(e) => editando && (editando.d.fim = e.currentTarget.value || null)} /></Campo>
  </FormModal>
{/if}
