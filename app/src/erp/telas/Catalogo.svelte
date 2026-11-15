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
  import Carregando from '$lib/ui/Carregando.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { guardarModelo, UNIDADES } from './servico';

  let lista = $state<ResumoServico[] | null>(null);
  let busca = $state('');
  let arquivados = $state(false);
  let modelos = $state<DadosServico[] | null>(null);
  let escolhendo = $state(false);

  let espera: ReturnType<typeof setTimeout> | undefined;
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

<div class="mx-auto max-w-6xl space-y-3 p-5">
  <div class="flex flex-wrap items-center gap-3">
    <h1 class="text-lg font-semibold">Catálogo de serviços</h1>
    <div class="ml-auto flex items-center gap-2">
      <input class="input w-64" placeholder="Buscar por nome, código ou categoria" bind:value={busca} oninput={() => { clearTimeout(espera); espera = setTimeout(carregar, 300); }} />
      <label class="flex items-center gap-2 text-[12px] text-texto-2"><input type="checkbox" bind:checked={arquivados} onchange={carregar} /> Arquivados</label>
      <button class="btn" onclick={abrirModelos}>Começar de um modelo</button>
      <a class="btn btn-primario" href="#/catalogo/novo">Novo</a>
    </div>
  </div>
  <section class="card">
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      <Vazio titulo={busca ? 'Nada encontrado' : 'O catálogo está vazio'}
        texto={busca ? '' : 'Cadastre os serviços que você vende sempre, com o checklist e o custo. Comece de um modelo pronto e ajuste.'}>
        {#snippet acao()}{#if !busca}<button class="btn btn-primario" onclick={abrirModelos}>Ver os modelos prontos</button>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Serviço</th><th>Categoria</th><th>Cobrança</th><th class="text-right">Preço base</th><th class="text-right">Custo</th><th class="text-right">Margem</th></tr></thead>
          <tbody>
            {#each lista as s (s.id)}
              <tr class="clicavel" onclick={() => ir(`/catalogo/${s.id}`)}>
                <td>
                  <div class="font-medium">{#if s.codigo}<span class="mr-1.5 font-mono text-[12px] text-texto-3">{s.codigo}</span>{/if}{s.nome}</div>
                  <div class="mt-0.5 flex gap-1">
                    {#if s.recorrente}<Badge texto="recorrente" tom="azul" />{/if}
                    {#if s.exige_art}<Badge texto="ART" tom="roxo" />{/if}
                    {#if s.avisos}<Badge texto={s.avisos === 1 ? '1 aviso' : `${s.avisos} avisos`} tom="amarelo" />{/if}
                  </div>
                </td>
                <td class="text-[12px]">{s.categoria ?? ''}</td>
                <td class="text-[12px]">{UNIDADES[s.unidade]}</td>
                <td class="num text-right">{s.preco_base ? moeda(s.preco_base) : '—'}</td>
                <td class="num text-right">{moeda(s.custo)}</td>
                <td class="num text-right {s.margem_percentual && Number(s.margem_percentual) < 0 ? 'text-perigo' : ''}">{s.margem_percentual ? pct(s.margem_percentual) : '—'}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
</div>

<Modal bind:aberto={escolhendo} titulo="Começar de um modelo" largura="max-w-2xl">
  {#if !modelos}
    <Carregando />
  {:else}
    <p class="mb-3 text-[12px] text-texto-2">Pontos de partida: o checklist é geral e os custos estão em zero. Confira com a norma e o seu jeito de trabalhar antes de salvar.</p>
    <div class="divide-y divide-borda rounded-[2px] border border-borda">
      {#each modelos as m (m.codigo)}
        <button class="flex w-full items-start gap-3 px-3 py-2.5 text-left hover:bg-superficie-2" onclick={() => usarModelo(m)}>
          <div class="min-w-0 flex-1">
            <div class="text-[13px] font-medium">{m.nome}</div>
            <div class="text-[12px] text-texto-2">{m.descricao}</div>
          </div>
          <span class="shrink-0 text-[12px] text-texto-3">{m.checklist.length} itens</span>
        </button>
      {/each}
    </div>
  {/if}
</Modal>
