<script lang="ts">
  // Orçamentos: a lista por status (sem as revisões substituídas), com busca no código, título ou
  // cliente. "Novo orçamento" abre um rascunho em branco. No molde de lista desde a 1.7 [F6-R02].
  import { criar } from '../criar.svelte';
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoOrcamento } from '../gerado/api';
  import { data as dataBr, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { STATUS } from './orcamento/comum';

  let lista = $state<ResumoOrcamento[] | null>(null);
  let busca = $state('');
  let status = $state('');

  /** Carrega todos (a busca vai ao servidor); as abas filtram aqui, para cada uma mostrar a contagem. */
  async function carregar() {
    try {
      lista = await chamar('orcamento_listar', { busca, status: '' });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  const ROTULOS: [string, string][] = [['', 'Todos'], ['rascunho', 'Rascunhos'], ['enviado', 'Enviados'], ['aceito', 'Aceitos'], ['recusado', 'Recusados']];
  const abas = $derived(ROTULOS.map(([id, rotulo]) => ({ id, rotulo, contagem: (lista ?? []).filter((o) => !id || o.status === id).length })));
  const vistos = $derived((lista ?? []).filter((o) => !status || o.status === status));
  const totalAberto = $derived((lista ?? []).filter((o) => o.status === 'enviado').reduce((s, o) => s + Number(o.valor), 0));
</script>

<MoldeLista titulo="Orçamentos" explicacao="As propostas de preço aos clientes, do rascunho à resposta. A linha abre o orçamento."
  bind:busca dicaBusca="Buscar por código, título ou cliente" onbuscar={carregar} {abas} bind:aba={status}>
  {#snippet acao()}<button class="btn btn-primario" onclick={() => criar('orcamento')}>Novo orçamento</button>{/snippet}
  {#snippet resumo()}{#if totalAberto > 0}Esperando resposta: <b class="num">{moeda(totalAberto)}</b>{/if}{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !vistos.length}
      <Vazio titulo={busca || status ? 'Nada encontrado' : 'Nenhum orçamento ainda'}
        texto={busca || status ? '' : 'Monte o primeiro a partir do catálogo: o custo, os impostos e a margem saem sozinhos.'}>
        {#snippet acao()}{#if !busca && !status}<button class="btn" onclick={() => criar('orcamento')}>Novo orçamento</button>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Código</th><th>Título</th><th>Cliente</th><th>Data</th><th>Validade</th><th class="text-right">Valor</th><th>Status</th></tr></thead>
          <tbody>
            {#each vistos as o (o.id)}
              <tr class="clicavel" onclick={() => ir(`/orcamentos/${o.id}`)}>
                <td class="font-mono t-legenda whitespace-nowrap">{o.codigo}{o.revisao > 1 ? ` · R${o.revisao}` : ''}</td>
                <td class="font-medium">{o.titulo}{#if o.opcoes > 1}<span class="ml-1 t-legenda text-texto-3">({o.opcoes} opções)</span>{/if}</td>
                <td class="t-legenda">{o.parceiro_nome}</td>
                <td class="t-legenda whitespace-nowrap">{dataBr(o.data)}</td>
                <td class="t-legenda whitespace-nowrap {o.vencido ? 'text-alerta' : ''}">{dataBr(o.valido_ate)}{o.vencido ? ' · vencido' : ''}</td>
                <td class="num text-right">{moeda(o.valor)}</td>
                <td><Badge texto={STATUS[o.status][0]} tom={STATUS[o.status][1]} /></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
</MoldeLista>
