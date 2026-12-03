<script lang="ts">
  // A aba Equipamentos da ficha do cliente (fase 8, F8-R01): os equipamentos da locadora, com a obra
  // onde estão e a próxima inspeção. "Novo equipamento" já vem com o cliente travado.
  // Fase 11 (F11-R04): o logo do cliente, que os relatórios de inspeção dos equipamentos dele usam.
  import type { ResumoEquipamento } from '../../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import { criar } from '../../criar.svelte';
  import { SITUACAO } from '../equipamentos/comum';
  import LogoCliente from './LogoCliente.svelte';

  let { cliente, lista }: { cliente: number; lista: ResumoEquipamento[] } = $props();
</script>

<section class="card" data-equipamentos-do-cliente>
  <div class="card-titulo">Equipamentos <button class="btn btn-sm ml-auto font-normal" onclick={() => criar('equipamento', { cliente })}>Novo equipamento</button></div>
  <div class="mb-3"><LogoCliente {cliente} /></div>
  {#if lista.length}
    <table class="tabela">
      <thead><tr><th>Equipamento</th><th>Tipo</th><th>Obra</th><th>Próxima inspeção</th></tr></thead>
      <tbody>
        {#each lista as e (e.id)}
          <tr class="clicavel" onclick={() => ir(`/equipamentos/${e.id}`)}>
            <td class="font-medium">{e.identificacao}</td>
            <td class="t-legenda">{e.tipo_nome}</td>
            <td class="t-legenda">{e.obra_nome ?? 'fora de obra'}</td>
            <td class="t-legenda">{e.proxima ? dataBr(e.proxima) : ''} {#if e.situacao}<Badge texto={SITUACAO[e.situacao][0]} tom={SITUACAO[e.situacao][1]} />{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {:else}
    <p class="px-4 py-3 t-legenda text-texto-3">Nenhum equipamento deste cliente.</p>
  {/if}
</section>
