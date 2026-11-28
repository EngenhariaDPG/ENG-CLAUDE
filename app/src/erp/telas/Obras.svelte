<script lang="ts">
  // As obras (fase 8 do acabamento, F8-R01): o lugar onde os equipamentos ficam, com a construtora que
  // alugou e quantos equipamentos estão lá agora. A linha abre a ficha da obra.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoObra } from '../gerado/api';
  import { ir } from '$lib/rota.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { criar } from '../criar.svelte';

  let lista = $state<ResumoObra[] | null>(null);
  let busca = $state('');
  let arquivadas = $state(false);

  async function carregar() {
    try {
      lista = await chamar('obra_listar', { busca, arquivadas });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  import Badge from '$lib/ui/Badge.svelte';
  import NoCno from './equipamentos/NoCno.svelte';
  import { chaveCno, SITUACAO_CNO } from './equipamentos/comum';
</script>

<MoldeLista titulo="Obras" explicacao="As obras das construtoras onde ficam os equipamentos das locadoras. A linha abre a obra com os equipamentos dela."
  bind:busca dicaBusca="Buscar por obra, construtora, endereço ou cidade" onbuscar={carregar}>
  {#snippet filtros()}
    <label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivadas} onchange={carregar} /> Ver arquivadas</label>
  {/snippet}
  {#snippet acao()}<NoCno compacto onconferido={carregar} /><button class="btn btn-primario" onclick={() => criar('obra')}>Nova obra</button>{/snippet}
  {#if !lista}
    <Carregando />
  {:else if !lista.length}
    <Vazio titulo={busca ? 'Nada encontrado' : 'Nenhuma obra ainda'} texto={busca ? '' : 'Cadastre a obra com a construtora e o contato no canteiro; depois leve os equipamentos para ela.'}>
      {#snippet acao()}{#if !busca}<button class="btn" onclick={() => criar('obra')}>Nova obra</button>{/if}{/snippet}
    </Vazio>
  {:else}
    <div class="overflow-x-auto">
      <table class="tabela" data-obras>
        <thead><tr><th>Obra</th><th>Construtora</th><th>Cidade</th><th>Contato no canteiro</th><th>No CNO</th><th>Equipamentos</th></tr></thead>
        <tbody>
          {#each lista as o (o.id)}
            <tr class="clicavel" onclick={() => ir(`/obras/${o.id}`)}>
              <td class="font-medium">{o.dados.nome}</td>
              <td class="t-legenda">{o.dados.construtora ?? ''}</td>
              <td class="t-legenda">{o.dados.cidade ?? ''}{o.dados.uf ? `/${o.dados.uf}` : ''}</td>
              <td class="t-legenda">{o.dados.contato_nome ?? ''}{o.dados.contato_telefone ? ` · ${o.dados.contato_telefone}` : ''}</td>
              <td>{#if chaveCno(o.no_cno)}{@const c = chaveCno(o.no_cno)!}<Badge texto={SITUACAO_CNO[c][0]} tom={SITUACAO_CNO[c][1]} />{:else if o.dados.cno}<span class="t-legenda text-texto-3">a conferir</span>{/if}</td>
              <td class="num t-legenda">{o.equipamentos}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</MoldeLista>
