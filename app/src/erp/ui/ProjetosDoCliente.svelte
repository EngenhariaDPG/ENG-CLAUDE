<script lang="ts">
  // Os projetos do cliente (1.2), na ficha dele: cliente → projeto. Cada linha abre o projeto, com o
  // cronograma, os orçamentos, contratos, OS, documentos e o financeiro dele; "Novo projeto" já vem
  // com o cliente.
  import { chamar, tratarErro } from '../api';
  import type { ResumoProjeto } from '../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import NovoProjeto from './NovoProjeto.svelte';
  import { STATUS } from '../telas/projetos/comum';

  let { cliente }: { cliente: number } = $props();
  let lista = $state<ResumoProjeto[]>([]);
  let novo = $state(false);

  $effect(() => {
    const c = cliente;
    chamar('projeto_listar', { parceiro_id: c }).then((l) => (lista = l), tratarErro);
  });
</script>

<section class="card">
  <div class="card-titulo">Projetos <button class="btn btn-sm ml-auto font-normal" onclick={() => (novo = true)}>Novo projeto</button></div>
  <table class="tabela">
    <tbody>
      {#each lista as p (p.id)}
        <tr class="clicavel" onclick={() => ir(`/projetos/${p.id}`)}>
          <td class="font-mono text-[12px] whitespace-nowrap">{p.codigo}</td>
          <td class="font-medium">{p.dados.titulo}</td>
          <td><Badge texto={STATUS[p.status][0]} tom={STATUS[p.status][1]} />{#if p.atrasado} <Badge texto="atrasado" tom="vermelho" />{/if}</td>
          <td class="num text-[12px]">{p.percentual}%</td>
          <td class="text-[12px] whitespace-nowrap text-texto-2">{p.entregue_em ? `entregue ${dataBr(p.entregue_em)}` : p.dados.entrega_prevista ? `entrega ${dataBr(p.dados.entrega_prevista)}` : ''}</td>
        </tr>
      {:else}
        <tr><td class="py-3 text-center text-[12px] text-texto-3">Nenhum projeto. O projeto junta o trabalho: cronograma, orçamentos, contrato, OS, documentos e financeiro.</td></tr>
      {/each}
    </tbody>
  </table>
</section>

<NovoProjeto bind:aberto={novo} {cliente} />
