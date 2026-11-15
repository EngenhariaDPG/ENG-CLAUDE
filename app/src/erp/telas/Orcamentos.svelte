<script lang="ts">
  // Orçamentos: a lista por status (sem as revisões substituídas), com busca no código, título ou
  // cliente. "Novo orçamento" abre um rascunho em branco.
  import { untrack } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoOrcamento } from '../gerado/api';
  import { data as dataBr, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { STATUS } from './orcamento/comum';

  let lista = $state<ResumoOrcamento[] | null>(null);
  let busca = $state('');
  let status = $state('');
  let espera: ReturnType<typeof setTimeout> | undefined;

  async function carregar() {
    try {
      lista = await chamar('orcamento_listar', { busca, status });
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void status;
    untrack(carregar);
  });
  const abas = [
    { id: '', rotulo: 'Todos' }, { id: 'rascunho', rotulo: 'Rascunhos' }, { id: 'enviado', rotulo: 'Enviados' },
    { id: 'aceito', rotulo: 'Aceitos' }, { id: 'recusado', rotulo: 'Recusados' },
  ];
  const totalAberto = $derived((lista ?? []).filter((o) => o.status === 'enviado').reduce((s, o) => s + Number(o.valor), 0));
</script>

<div class="mx-auto max-w-6xl space-y-3 p-5">
  <div class="flex flex-wrap items-center gap-3">
    <h1 class="text-lg font-semibold">Orçamentos</h1>
    <div class="ml-auto flex items-center gap-2">
      <input class="input w-72" placeholder="Buscar por código, título ou cliente" bind:value={busca} oninput={() => { clearTimeout(espera); espera = setTimeout(carregar, 300); }} />
      <a class="btn btn-primario" href="#/orcamentos/novo">Novo orçamento</a>
    </div>
  </div>
  <div class="flex items-end gap-3">
    <Abas {abas} bind:atual={status} />
    {#if totalAberto > 0}<span class="ml-auto pb-2 text-[12px] text-texto-2">Esperando resposta: <b class="num">{moeda(totalAberto)}</b></span>{/if}
  </div>
  <section class="card">
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      <Vazio titulo={busca || status ? 'Nada encontrado' : 'Nenhum orçamento ainda'}
        texto={busca || status ? '' : 'Monte o primeiro a partir do catálogo: o custo, os impostos e a margem saem sozinhos.'}>
        {#snippet acao()}{#if !busca && !status}<a class="btn btn-primario" href="#/orcamentos/novo">Novo orçamento</a>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Código</th><th>Título</th><th>Cliente</th><th>Data</th><th>Validade</th><th class="text-right">Valor</th><th>Status</th></tr></thead>
          <tbody>
            {#each lista as o (o.id)}
              <tr class="clicavel" onclick={() => ir(`/orcamentos/${o.id}`)}>
                <td class="font-mono text-[12px] whitespace-nowrap">{o.codigo}{o.revisao > 1 ? ` · R${o.revisao}` : ''}</td>
                <td class="font-medium">{o.titulo}{#if o.opcoes > 1}<span class="ml-1 text-[12px] text-texto-3">({o.opcoes} opções)</span>{/if}</td>
                <td class="text-[12px]">{o.parceiro_nome}</td>
                <td class="text-[12px] whitespace-nowrap">{dataBr(o.data)}</td>
                <td class="text-[12px] whitespace-nowrap {o.vencido ? 'text-alerta' : ''}">{dataBr(o.valido_ate)}{o.vencido ? ' · vencido' : ''}</td>
                <td class="num text-right">{moeda(o.valor)}</td>
                <td><Badge texto={STATUS[o.status][0]} tom={STATUS[o.status][1]} /></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
</div>
