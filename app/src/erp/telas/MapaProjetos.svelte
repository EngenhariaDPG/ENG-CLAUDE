<script lang="ts">
  // O mapa dos projetos (ERP 1.4, ADR 0049): a aba Mapa de Projetos. Cada projeto no ponto do cliente
  // dele, na cor da situação; "Localizar" procura os endereços dos clientes (os mesmos do mapa dos
  // clientes). Mostra os abertos ou, marcando, também os concluídos e cancelados.
  import { chamar } from '../api';
  import MapaTela from '$lib/ui/MapaTela.svelte';
  import { COR_MAPA } from '$lib/situacao';

  let todos = $state(false);
  let tela = $state<ReturnType<typeof MapaTela> | null>(null);
  // as cores de situação dos dois programas (fase 6, F6-R01): as mesmas das etiquetas
  const cores = { planejado: COR_MAPA.cinza, em_andamento: COR_MAPA.azul, pausado: COR_MAPA.amarelo, concluido: COR_MAPA.verde, cancelado: COR_MAPA.cinza };
  const legenda = { planejado: 'Planejados', em_andamento: 'Em andamento', pausado: 'Pausados', concluido: 'Concluídos', cancelado: 'Cancelados' };
</script>

<MapaTela bind:this={tela} titulo="Mapa dos projetos" {cores} {legenda}
  carregar={() => chamar('projeto_mapa', { todos })}
  localizar={() => chamar('mapa_localizar', { limite: 5 })}>
  {#snippet filtros()}
    <label class="flex items-center gap-2 text-[13px]">
      <input type="checkbox" bind:checked={todos} onchange={() => tela?.recarregar()} /> Também os concluídos e cancelados
    </label>
  {/snippet}
</MapaTela>
