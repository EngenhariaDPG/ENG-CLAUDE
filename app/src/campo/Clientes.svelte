<script lang="ts">
  // Os clientes no celular (fase 15, F15-R02): a lista com a busca pelo nome, a cidade e o CNPJ, e o cadastro novo.
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import Busca from './Busca.svelte';
  import { visao } from './nucleo.svelte';
  import { ir } from './navegacao.svelte';
  import { achou } from './texto';

  const v = $derived(visao());
  let busca = $state('');
  const lista = $derived(
    v.clientes.filter((c) => achou(busca, c.nome, c.cidade, c.cnpj)).sort((a, b) => a.nome.localeCompare(b.nome, 'pt-BR')),
  );
  /** quantos equipamentos de cada cliente */
  const equipamentos = $derived(
    v.equipamentos.reduce((m, e) => m.set(e.resumo.parceiro_id, (m.get(e.resumo.parceiro_id) ?? 0) + 1), new Map<number, number>()),
  );
</script>

<section class="space-y-2" data-clientes>
  <button class="btn btn-primario min-h-11 w-full justify-center" onclick={() => ir({ nome: 'cliente-form', id: null })} data-novo-cliente>Novo cliente</button>
  <Busca bind:valor={busca} dica="Buscar pelo nome, cidade ou CNPJ" />
  {#each lista as c (c.id)}
    <button class="t-cartao block w-full space-y-1 text-left" onclick={() => ir({ nome: 'cliente', id: c.id })} data-cliente-item={c.id}>
      <span class="flex items-center justify-between gap-2">
        <span class="font-medium">{c.nome}</span>
        {#if v.clientesPendentes.has(c.id)}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA.amarelo}">mudança para o ERP</span>{/if}
      </span>
      <span class="block t-legenda text-texto-3">
        {[c.cidade && c.uf ? `${c.cidade}/${c.uf}` : c.cidade, `${equipamentos.get(c.id) ?? 0} equipamento(s)`].filter(Boolean).join(' · ')}
      </span>
    </button>
  {/each}
  {#if !v.clientes.length}<p class="t-legenda text-texto-3">Nenhum cliente ainda.</p>
  {:else if !lista.length}<p class="t-legenda text-texto-3">Nada com "{busca}".</p>{/if}
</section>
