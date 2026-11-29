<script lang="ts">
  // Catálogo de serviços: a lista com custo pela composição e margem sobre o preço base. "Novo"
  // abre um serviço em branco; "Começar de um modelo" traz um dos modelos prontos (PMOC, NR-13,
  // linha de vida, rigging, laudo, visita) para você ajustar antes de salvar.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { DadosServico, ResumoServico } from '../gerado/api';
  import { moeda, pct } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { guardarModelo, UNIDADES } from './servico';
  import ImportarSinapi from '../ui/ImportarSinapi.svelte';
  // [F10-R07] os preços de referência da Caixa
  let sinapi = $state(false);

  let lista = $state<ResumoServico[] | null>(null);
  let busca = $state('');
  let arquivados = $state(false);
  let modelos = $state<DadosServico[] | null>(null);
  let escolhendo = $state(false);

  async function carregar() {
    try {
      lista = await chamar('servico_listar', { busca, arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  async function abrirModelos() {
    escolhendo = true;
    if (!modelos) {
      try {
        modelos = await chamar('servico_modelos');
      } catch (e) {
        tratarErro(e);
      }
    }
  }
  function usarModelo(m: DadosServico) {
    guardarModelo(m);
    escolhendo = false;
    ir('/catalogo/novo');
  }
</script>

<MoldeLista titulo="Catálogo de serviços" explicacao="O que a empresa vende, com o custo pela composição e a margem sobre o preço. A linha abre o serviço."
  bind:busca dicaBusca="Buscar por nome, código ou categoria" onbuscar={carregar}>
  {#snippet filtros()}<label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivados} onchange={carregar} /> Ver arquivados</label>{/snippet}
  {#snippet outras()}<button class="btn" onclick={abrirModelos}>Começar de um modelo</button><button class="btn" onclick={() => (sinapi = true)}>Importar o SINAPI</button>{/snippet}
  {#snippet acao()}<a class="btn btn-primario" href="#/catalogo/novo">Novo</a>{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      <Vazio titulo={busca ? 'Nada encontrado' : 'O catálogo está vazio'}
        texto={busca ? '' : 'Cadastre os serviços que você vende sempre, com o checklist e o custo. Comece de um modelo pronto e ajuste.'}>
        {#snippet acao()}{#if !busca}<button class="btn" onclick={abrirModelos}>Ver os modelos prontos</button>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Serviço</th><th>Categoria</th><th>Cobrança</th><th class="text-right">Preço base</th><th class="text-right">Custo</th><th class="text-right">Margem</th></tr></thead>
          <tbody>
            {#each lista as s (s.id)}
              <tr class="clicavel" onclick={() => ir(`/catalogo/${s.id}`)}>
                <td>
                  <div class="font-medium">{#if s.codigo}<span class="mr-1.5 font-mono t-legenda text-texto-3">{s.codigo}</span>{/if}{s.nome}</div>
                  <div class="mt-0.5 flex gap-1">
                    {#if s.recorrente}<Badge texto="recorrente" tom="azul" />{/if}
                    {#if s.exige_art}<Badge texto="ART" tom="cinza" />{/if}
                    {#if s.avisos}<Badge texto={s.avisos === 1 ? '1 aviso' : `${s.avisos} avisos`} tom="amarelo" />{/if}
                  </div>
                </td>
                <td class="t-legenda">{s.categoria ?? ''}</td>
                <td class="t-legenda">{UNIDADES[s.unidade]}</td>
                <td class="num text-right">{s.preco_base ? moeda(s.preco_base) : '—'}</td>
                <td class="num text-right">{moeda(s.custo)}</td>
                <td class="num text-right {s.margem_percentual && Number(s.margem_percentual) < 0 ? 'text-perigo' : ''}">{s.margem_percentual ? pct(s.margem_percentual) : '—'}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
</MoldeLista>

<Modal bind:aberto={escolhendo} titulo="Começar de um modelo" largura="max-w-2xl">
  {#if !modelos}
    <Carregando />
  {:else}
    <p class="mb-3 t-legenda text-texto-2">Pontos de partida: o checklist é geral e os custos estão em zero. Confira com a norma e o seu jeito de trabalhar antes de salvar.</p>
    <div class="divide-y divide-borda rounded-[2px] border border-borda">
      {#each modelos as m (m.codigo)}
        <button class="flex w-full items-start gap-3 px-3 py-2.5 text-left hover:bg-superficie-2" onclick={() => usarModelo(m)}>
          <div class="min-w-0 flex-1">
            <div class="t-texto font-medium">{m.nome}</div>
            <div class="t-legenda text-texto-2">{m.descricao}</div>
          </div>
          <span class="shrink-0 t-legenda text-texto-3">{m.checklist.length} itens</span>
        </button>
      {/each}
    </div>
  {/if}
</Modal>

<ImportarSinapi bind:aberto={sinapi} />
