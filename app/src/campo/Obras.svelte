<script lang="ts">
  // As obras no celular (fase 15, F15-R03): a lista com a busca pelo nome, a construtora, o endereço e a cidade, quantos
  // equipamentos estão em cada uma e a obra nova.
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import Busca from './Busca.svelte';
  import { visao } from './nucleo.svelte';
  import { ir } from './navegacao.svelte';
  import { achou } from './texto';

  const v = $derived(visao());
  let busca = $state('');
  const lista = $derived(
    v.obras.filter((o) => achou(busca, o.dados.nome, o.dados.construtora, o.dados.endereco, o.dados.cidade))
      .sort((a, b) => a.dados.nome.localeCompare(b.dados.nome, 'pt-BR')),
  );
  const naObra = (id: number) => v.equipamentos.filter((e) => e.resumo.obra_id === id).length;
</script>

<section class="space-y-2" data-obras>
  <button class="btn btn-primario min-h-11 w-full justify-center" onclick={() => ir({ nome: 'obra-form', id: null })} data-nova-obra-abrir>Nova obra</button>
  <Busca bind:valor={busca} dica="Buscar pelo nome, construtora ou endereço" />
  {#each lista as o (o.id)}
    <button class="t-cartao block w-full space-y-1 text-left" onclick={() => ir({ nome: 'obra', id: o.id })} data-obra-item={o.id}>
      <span class="flex items-center justify-between gap-2">
        <span class="font-medium">{o.dados.nome}</span>
        {#if v.obrasPendentes.has(o.id)}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA.amarelo}">mudança para o ERP</span>{/if}
      </span>
      <span class="block t-legenda text-texto-3">
        {[o.dados.construtora, o.dados.cidade, `${naObra(o.id)} equipamento(s)`, o.dados.latitude != null ? 'com GPS' : null].filter(Boolean).join(' · ')}
      </span>
    </button>
  {/each}
  {#if !v.obras.length}<p class="t-legenda text-texto-3">Nenhuma obra ainda.</p>
  {:else if !lista.length}<p class="t-legenda text-texto-3">Nada com "{busca}".</p>{/if}
</section>
