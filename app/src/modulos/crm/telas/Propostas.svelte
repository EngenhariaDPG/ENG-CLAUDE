<script lang="ts">
  // Propostas: todas as propostas, por status, com busca no código, cliente ou título. No molde de
  // lista desde a 2.45 [F6-R02]; a proposta nasce de uma oportunidade, então não há "Nova" aqui.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '$lib/api';
  import { ir, rota } from '$lib/rota.svelte';
  import type { Proposta, StatusProposta } from '$lib/tipos';
  import { data, moeda, rotulo, STATUS_PROPOSTA, tom } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';

  let lista = $state<Proposta[] | null>(null);
  // `?status=enviada` vem dos números e do Hoje (2.43, F4-R08): a lista já abre na aba
  const pedido = (rota.consulta.get('status') as StatusProposta | null) ?? '';
  let substituidas = $state(pedido === 'substituida');
  let status = $state<string>(pedido === 'substituida' ? '' : pedido);
  let texto = $state('');

  /** Carrega todas (sem as substituídas, ou só elas com "Ver substituídas"); as abas filtram aqui,
   * para cada uma mostrar a contagem [F6-R02]. */
  async function carregar() {
    try {
      lista = await chamar('proposta_listar', { filtro: { status: substituidas ? 'substituida' : null, texto } });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  const ROTULOS: [string, string][] = [['', 'Todas'], ['rascunho', 'Rascunhos'], ['enviada', 'Enviadas'], ['aceita', 'Aceitas'], ['recusada', 'Recusadas'], ['expirada', 'Expiradas']];
  const abas = $derived(ROTULOS.map(([id, rotulo]) => ({ id, rotulo, contagem: (lista ?? []).filter((p) => !id || p.status === id).length })));
  const vistos = $derived((lista ?? []).filter((p) => !status || p.status === status));
  const totalEnviadas = $derived((lista ?? []).filter((p) => p.status === 'enviada').reduce((s, p) => s + Number(p.total), 0));
</script>

<MoldeLista titulo="Propostas" explicacao="As propostas enviadas aos clientes; cada uma nasce de uma oportunidade do funil. A linha abre a proposta."
  bind:busca={texto} dicaBusca="Buscar por código, cliente ou título" onbuscar={carregar} {abas} bind:aba={status}>
  {#snippet filtros()}<label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={substituidas} onchange={carregar} /> Ver substituídas</label>{/snippet}
  {#snippet resumo()}{#if totalEnviadas > 0}Em aberto (enviadas): <b class="num">{moeda(totalEnviadas)}</b>{/if}{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !vistos.length}
      <Vazio titulo={texto || status ? 'Nada encontrado' : 'Nenhuma proposta'} texto="Abra uma oportunidade no funil e clique em “Nova proposta”.">
        {#snippet acao()}<button class="btn btn-primario" onclick={() => ir('/funil')}>Ir para o funil</button>{/snippet}
      </Vazio>
    {:else}
      <table class="tabela">
        <thead><tr><th>Proposta</th><th>Cliente</th><th>Status</th><th>Enviada</th><th>Validade</th><th class="num">Total</th></tr></thead>
        <tbody>
          {#each vistos as p (p.id)}
            <tr class="clicavel" onclick={() => ir(`/propostas/${p.id}`)}>
              <td><div class="font-medium">{p.codigo} <span class="text-texto-3">Rev.{p.revisao}</span></div><div class="t-legenda text-texto-3">{p.titulo}</div></td>
              <td>{p.empresa_nome}</td>
              <td><Badge texto={rotulo(STATUS_PROPOSTA, p.status)} tom={tom(p.status)} /></td>
              <td>{data(p.enviada_em)}</td>
              <td>{data(p.validade)}</td>
              <td class="num font-medium">{moeda(p.total)}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
</MoldeLista>
