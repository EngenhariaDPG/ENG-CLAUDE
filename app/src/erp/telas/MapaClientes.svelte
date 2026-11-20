<script lang="ts">
  import { COR_MAPA } from '$lib/situacao';
  // O mapa dos clientes e fornecedores do Eng ERP (1.3, ADR 0048): a tela comum do mapa
  // (`$lib/ui/MapaTela`) com o filtro de quem aparece.
  import { chamar } from '../api';
  import MapaTela from '$lib/ui/MapaTela.svelte';

  let papel = $state<'cliente' | 'fornecedor' | ''>('cliente');
  let tela = $state<ReturnType<typeof MapaTela> | null>(null);
  // grupos, não situações: azul e cinza das cinco cores (fase 6, F6-R01)
  const cores = { cliente: COR_MAPA.azul, fornecedor: COR_MAPA.cinza };
  const legenda = { cliente: 'Clientes', fornecedor: 'Fornecedores' };
</script>

<MapaTela bind:this={tela} {cores} {legenda}
  carregar={() => chamar('mapa_clientes', { papel: papel || null })}
  localizar={() => chamar('mapa_localizar', { limite: 5 })}>
  {#snippet filtros()}
    <select class="input w-48" bind:value={papel} onchange={() => tela?.recarregar()} aria-label="Quem aparece">
      <option value="cliente">Clientes</option>
      <option value="fornecedor">Fornecedores</option>
      <option value="">Clientes e fornecedores</option>
    </select>
  {/snippet}
</MapaTela>
