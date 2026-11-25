<script lang="ts">
  // A janela de criar do ERP (F6-R04), montada uma vez no App: mostra a janela curta do que
  // `criar()` pediu (`../../criar.svelte.ts`) e esquece o pedido quando ela fecha. Mudar de tela
  // (voltar do navegador, um link do aviso de repetido) fecha a janela: ela é da tela onde abriu.
  import { untrack } from 'svelte';
  import { rota } from '$lib/rota.svelte';
  import { criacao } from '../../criar.svelte';
  import NovaOs from './NovaOs.svelte';
  import NovaObra from './NovaObra.svelte';
  import NovoCliente from './NovoCliente.svelte';
  import NovoContrato from './NovoContrato.svelte';
  import NovoEquipamento from './NovoEquipamento.svelte';
  import NovoOrcamento from './NovoOrcamento.svelte';
  import NovoProjeto from './NovoProjeto.svelte';

  // uma janela por tipo; fechar (Cancelar, Esc ou depois de criar) zera o pedido
  let aberto = $state(false);
  // a tela onde a janela abriu
  let abertoEm = '';
  $effect(() => {
    aberto = criacao.tipo !== null;
    if (aberto) abertoEm = untrack(() => rota.caminho);
  });
  $effect(() => {
    const agora = rota.caminho;
    if (untrack(() => aberto) && agora !== abertoEm) aberto = false;
  });
  $effect(() => {
    if (!aberto) criacao.tipo = null;
  });
</script>

{#if criacao.tipo === 'cliente'}<NovoCliente bind:aberto />
{:else if criacao.tipo === 'projeto'}<NovoProjeto bind:aberto cliente={criacao.cliente} />
{:else if criacao.tipo === 'orcamento'}<NovoOrcamento bind:aberto cliente={criacao.cliente} projeto={criacao.projeto} />
{:else if criacao.tipo === 'contrato'}<NovoContrato bind:aberto cliente={criacao.cliente} />
{:else if criacao.tipo === 'os'}<NovaOs bind:aberto cliente={criacao.cliente} projeto={criacao.projeto} />
{:else if criacao.tipo === 'equipamento'}<NovoEquipamento bind:aberto cliente={criacao.cliente} />
{:else if criacao.tipo === 'obra'}<NovaObra bind:aberto />
{/if}
