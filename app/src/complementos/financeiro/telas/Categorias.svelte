<script lang="ts">
  // O plano de contas: as categorias de receita e de despesa, cada uma numa linha do DRE (o DRE
  // gerencial, na aba DRE). As de pró-labore, salários e encargos marcam "folha", que entra no fator
  // R do Simples. Vem com um plano de partida de escritório de engenharia.
  import { onMount } from 'svelte';
  import type { Categoria, DadosCategoria } from '../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { GRUPOS } from '../comum';
  import { chamar, contexto, executar, tratar } from '../contexto';

  let lista = $state<Categoria[] | null>(null);
  let editando = $state<{ id: number | null; d: DadosCategoria } | null>(null);

  onMount(async () => {
    try {
      lista = await chamar('fin_categorias');
    } catch (e) {
      contexto().tratarErro(e);
    }
  });
  async function arquivar(c: Categoria) {
    if ((await executar('fin_categoria_arquivar', { id: c.id }, 'Categoria arquivada')) !== null) lista = await chamar('fin_categorias');
  }
  const form = new Formulario(async () => {
    if (!editando) return;
    lista = await chamar('fin_categoria_salvar', { id: editando.id, dados: $state.snapshot(editando.d) });
    contexto().ok('Categoria salva');
    editando = null;
  }, tratar);
</script>

<div class="flex justify-end"><button class="btn btn-primario" onclick={() => (editando = { id: null, d: { nome: '', tipo: 'despesa', grupo: 'despesas_operacionais', folha: false } })}>Nova categoria</button></div>
<section class="card">
  {#if !lista}
    <Carregando />
  {:else}
    <table class="tabela">
      <thead><tr><th>Categoria</th><th>Tipo</th><th>Linha do DRE</th><th></th></tr></thead>
      <tbody>
        {#each lista as c (c.id)}
          <tr>
            <td class="font-medium">{c.nome}</td>
            <td class="text-[12px]">{c.tipo === 'receita' ? 'Receita' : 'Despesa'}</td>
            <td class="text-[12px]">{GRUPOS[c.grupo] ?? c.grupo}{#if c.folha}<span class="ml-1 text-[11px] text-texto-3">· folha do fator R</span>{/if}</td>
            <td class="text-right whitespace-nowrap"><button class="btn btn-sm" onclick={() => (editando = { id: c.id, d: { nome: c.nome, tipo: c.tipo, grupo: c.grupo, folha: c.folha } })}>Editar</button> <button class="btn btn-fantasma btn-sm" onclick={() => arquivar(c)}>Arquivar</button></td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</section>

{#if editando}
  <FormModal bind:aberto={() => editando !== null, (v) => { if (!v) editando = null; }} titulo={editando.id ? 'Editar categoria' : 'Nova categoria'} {form}>
    <Campo rotulo="Nome" obrigatorio classe="inteiro" erro={form.de('nome', 'Dê um nome')}><input class="input" bind:value={editando.d.nome} /></Campo>
    <Campo rotulo="Tipo"><select class="input" bind:value={editando.d.tipo}><option value="receita">Receita</option><option value="despesa">Despesa</option></select></Campo>
    <Campo rotulo="Linha do DRE" erro={form.de('grupo', 'Escolha')}><select class="input" bind:value={editando.d.grupo}>{#each Object.entries(GRUPOS) as [g, r] (g)}<option value={g}>{r}</option>{/each}</select></Campo>
    {#if editando.d.tipo === 'despesa'}<label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={editando.d.folha} /> É folha (pró-labore, salários, encargos): entra no fator R do Simples</label>{/if}
  </FormModal>
{/if}
