<script lang="ts">
  // Os orçamentos, contratos e OS de um cliente, na ficha dele (F3-R04): tabelas curtas, cada linha
  // abre a ficha da coisa. `so="abertos"` mostra só o que ainda está andando (orçamento em rascunho ou
  // enviado, contrato em rascunho ou ativo), para o Resumo. Uma lista vazia não aparece.
  import type { ResumoContrato, ResumoOrcamento, ResumoOs } from '../../gerado/api';
  import { data as dataBr, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import { STATUS as ST_ORC } from '../orcamento/comum';
  import { STATUS as ST_CT } from '../contrato/comum';
  import { STATUS as ST_OS } from '../os/comum';

  let { orcamentos, contratos, ordens, so = 'todos' }: { orcamentos: ResumoOrcamento[]; contratos: ResumoContrato[]; ordens: ResumoOs[]; so?: 'todos' | 'abertos' } = $props();
  const orc = $derived(so === 'abertos' ? orcamentos.filter((o) => o.status === 'rascunho' || o.status === 'enviado') : orcamentos);
  const ct = $derived(so === 'abertos' ? contratos.filter((c) => c.status === 'rascunho' || c.status === 'ativo') : contratos);
</script>

{#if orc.length}
  <section class="card mb-4">
    <div class="card-titulo">Orçamentos{so === 'abertos' ? ' em aberto' : ''}</div>
    <table class="tabela"><tbody>
      {#each orc as o (o.id)}
        <tr class="clicavel" onclick={() => ir(`/orcamentos/${o.id}`)}>
          <td class="font-mono text-[12px] whitespace-nowrap">{o.codigo} rev. {o.revisao}</td>
          <td>{o.titulo}</td>
          <td class="whitespace-nowrap">{dataBr(o.data)}</td>
          <td class="text-right whitespace-nowrap">{moeda(o.valor)}</td>
          <td><Badge texto={ST_ORC[o.status][0]} tom={ST_ORC[o.status][1]} /></td>
        </tr>
      {/each}
    </tbody></table>
  </section>
{/if}
{#if ct.length}
  <section class="card mb-4">
    <div class="card-titulo">Contratos{so === 'abertos' ? ' ativos e em rascunho' : ''}</div>
    <table class="tabela"><tbody>
      {#each ct as c (c.id)}
        <tr class="clicavel" onclick={() => ir(`/contratos/${c.id}`)}>
          <td class="font-mono text-[12px] whitespace-nowrap">{c.codigo}</td>
          <td>{c.titulo}</td>
          <td class="whitespace-nowrap">{dataBr(c.inicio)}{c.fim ? ` a ${dataBr(c.fim)}` : ''}</td>
          <td class="text-right whitespace-nowrap">{moeda(c.valor)}</td>
          <td><Badge texto={ST_CT[c.status][0]} tom={ST_CT[c.status][1]} /></td>
        </tr>
      {/each}
    </tbody></table>
  </section>
{/if}
{#if ordens.length}
  <section class="card mb-4">
    <div class="card-titulo">Ordens de serviço</div>
    <table class="tabela"><tbody>
      {#each ordens as o (o.id)}
        <tr class="clicavel" onclick={() => ir(`/os/${o.id}`)}>
          <td class="font-mono text-[12px] whitespace-nowrap">{o.codigo}</td>
          <td>{o.titulo}</td>
          <td class="whitespace-nowrap {o.atrasada ? 'text-perigo' : ''}">{dataBr(o.data_prevista)}</td>
          <td><Badge texto={ST_OS[o.status][0]} tom={ST_OS[o.status][1]} /></td>
        </tr>
      {/each}
    </tbody></table>
  </section>
{/if}
{#if !orc.length && !ct.length && !ordens.length && so === 'todos'}
  <p class="card px-4 py-6 text-center text-[13px] text-texto-3">Nada por aqui ainda.</p>
{/if}
