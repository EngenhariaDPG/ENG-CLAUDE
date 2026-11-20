<script lang="ts">
  import { COR_MAPA } from '$lib/situacao';
  // O mapa dos clientes do Eng CRM (2.41, ADR 0048): a tela comum do mapa (`$lib/ui/MapaTela`) com
  // os filtros do CRM — só os clientes ou todas as empresas e, pedido do Denys, a opção de mostrar
  // também os contatos de uma campanha (em laranja), para ver a prospecção perto dos clientes.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '$lib/api';
  import MapaTela from '$lib/ui/MapaTela.svelte';

  let todas = $state(false);
  let campanha = $state<number | null>(null);
  let campanhas = $state<{ id: number; nome: string }[]>([]);
  let tela = $state<ReturnType<typeof MapaTela> | null>(null);
  // grupos com as cinco cores de situação (fase 6, F6-R01): cliente é venda feita, campanha é em andamento
  const cores = { cliente: COR_MAPA.verde, empresa: COR_MAPA.cinza, campanha: COR_MAPA.azul };
  const legenda = { cliente: 'Clientes', empresa: 'Outras empresas', campanha: 'Contatos da campanha' };

  onMount(async () => {
    try {
      campanhas = (await chamar('campanha_listar', {})).map((c) => ({ id: c.id, nome: c.nome }));
    } catch (e) {
      tratarErro(e);
    }
  });
</script>

<MapaTela bind:this={tela} {cores} {legenda}
  carregar={() => chamar('mapa_clientes', { todas, campanha_id: campanha })}
  localizar={() => chamar('mapa_localizar', { todas, campanha_id: campanha, limite: 5 })}>
  {#snippet filtros()}
    <label class="flex items-center gap-1.5 text-[13px]"><input type="checkbox" bind:checked={todas} onchange={() => tela?.recarregar()} /> Todas as empresas</label>
    <select class="input w-96" bind:value={campanha} onchange={() => tela?.recarregar()} aria-label="Campanha">
      <option value={null}>Sem os contatos de campanha</option>
      {#each campanhas as c (c.id)}<option value={c.id}>Com a campanha: {c.nome}</option>{/each}
    </select>
  {/snippet}
</MapaTela>
