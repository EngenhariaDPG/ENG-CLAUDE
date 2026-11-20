<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '$lib/api';
  import { ir, rota } from '$lib/rota.svelte';
  import type { Proposta, StatusProposta } from '$lib/tipos';
  import { data, moeda, rotulo, STATUS_PROPOSTA, tom } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';

  let lista = $state<Proposta[] | null>(null);
  // `?status=enviada` vem dos números e do Hoje (2.43, F4-R08): a lista já abre filtrada
  let status = $state<StatusProposta | ''>((rota.consulta.get('status') as StatusProposta | null) ?? '');
  let texto = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function carregar() {
    try {
      lista = await chamar('proposta_listar', { filtro: { status: status || null, texto } });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  const filtrar = () => { clearTimeout(timer); timer = setTimeout(carregar, 180); };
  const totalEnviadas = $derived((lista ?? []).filter((p) => p.status === 'enviada').reduce((s, p) => s + Number(p.total), 0));
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4">
    <h1 class="titulo-pagina">Propostas</h1>
    <p class="sub">Propostas são criadas a partir de uma oportunidade. Em aberto (enviadas): {moeda(totalEnviadas)}</p>
  </div>
  <div class="card">
    <div class="flex items-center gap-3 border-b border-borda px-3 py-2">
      <input class="input max-w-sm" placeholder="Código, cliente ou título…" bind:value={texto} oninput={filtrar} />
      <select class="input w-64 shrink-0" bind:value={status} onchange={carregar}>
        <option value="">Todas (exceto substituídas)</option>
        {#each Object.entries(STATUS_PROPOSTA) as [k, v] (k)}<option value={k}>{v}</option>{/each}
      </select>
    </div>
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      <Vazio titulo="Nenhuma proposta" texto="Abra uma oportunidade no funil e clique em “Nova proposta”.">
        {#snippet acao()}<button class="btn btn-primario" onclick={() => ir('/funil')}>Ir para o funil</button>{/snippet}
      </Vazio>
    {:else}
      <table class="tabela">
        <thead><tr><th>Proposta</th><th>Cliente</th><th>Status</th><th>Enviada</th><th>Validade</th><th class="num">Total</th></tr></thead>
        <tbody>
          {#each lista as p (p.id)}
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
  </div>
</div>
