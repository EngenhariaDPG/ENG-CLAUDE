<script lang="ts">
  // Base da Receita (fase 25, F25-R03): a lista das empresas da base local da Receita com os mesmos filtros da
  // campanha nova (UFs, setores, cidades, nome, porte e o perfil: contato, idade, capital, estabelecimentos,
  // natureza jurídica, bairro e CEP), 100 por página, na ordem escolhida. "Exportar CSV" grava a lista inteira
  // (até 50.000) na pasta Exportações; "Criar campanha com estes filtros" abre a campanha nova já preenchida.
  import { onMount } from 'svelte';
  import { chamar, executar, noDesktop, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { ir } from '$lib/rota.svelte';
  import { cnpj, data, inteiro, PORTES, telefone, UFS } from '$lib/formato';
  import { faixaDe } from '$lib/faixas';
  import type { Faixa, Filtros, ListaDaBase, Setor } from '$lib/tipos';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import PerfilEmpresas from '../PerfilEmpresas.svelte';
  import FiltroBases from '../FiltroBases.svelte';
  import { filtrosDaBase } from '../filtrosDaBase.svelte';
  import { perfilParaFiltros, perfilVazio, type Perfil } from '../perfil';

  /** As ordens da lista. */
  const ORDENS: [string, string][] = [
    ['prioridade', 'Prioridade (contato, porte, capital)'],
    ['capital_maior', 'Maior capital social'],
    ['capital_menor', 'Menor capital social'],
    ['mais_antiga', 'Mais antigas'],
    ['mais_nova', 'Mais novas'],
    ['estabelecimentos', 'Mais estabelecimentos'],
    ['nome', 'Nome (A a Z)'],
  ];

  let importadas = $state<string[]>([]);
  let ufs = $state<string[]>([]);
  let setores = $state<Setor[]>([]);
  let setoresIds = $state<number[]>([]);
  let nome = $state('');
  let portes = $state<string[]>([]);
  let perfil = $state<Perfil>(perfilVazio());
  // [F27-R06] o público pelas bases importadas (está / não está na base)
  let basesTem = $state<string[]>([]);
  let basesFora = $state<string[]>([]);
  let soMatriz = $state(false);
  let tirarIndividual = $state(false);
  let faixasCapital = $state<Faixa[]>([]);
  let ordem = $state('prioridade');
  let pagina = $state(1);
  let lista = $state<ListaDaBase | null>(null);
  let carregando = $state(false);
  let verFiltros = $state(true);

  onMount(async () => {
    try {
      importadas = (await chamar('receita_status')).importadas.map((i) => i.uf);
      if (importadas.length === 1) ufs = [...importadas];
      setores = await chamar('setor_listar');
      faixasCapital = await chamar('campanha_faixas_capital');
    } catch (e) {
      tratarErro(e);
    }
  });

  /** Os filtros da tela (os mesmos da campanha; a lista não tira clientes nem quem está em campanha). */
  function filtrosDaTela(): Filtros {
    return {
      ufs,
      setores: setoresIds,
      cnaes: [],
      municipios: [],
      incluir_secundarios: false,
      palavras: nome.trim() || null,
      portes,
      ...perfilParaFiltros(perfil),
      so_matriz: soMatriz,
      excluir_individual: tirarIndividual,
      excluir_clientes: false,
      excluir_outras_campanhas: false,
      bases: basesTem,
      fora_das_bases: basesFora,
      manter_punidas: true,
      so_condominios: false,
    };
  }

  let espera: ReturnType<typeof setTimeout> | undefined;
  // qualquer filtro muda: volta à página 1 e pede de novo (meio segundo depois da última mudança)
  $effect(() => {
    JSON.stringify(filtrosDaTela());
    void ordem;
    pagina = 1;
    clearTimeout(espera);
    espera = setTimeout(carregar, 500);
  });

  async function carregar() {
    if (!ufs.length) return (lista = null);
    carregando = true;
    try {
      lista = await chamar('campanha_base_listar', { filtros: filtrosDaTela(), ordem, pagina });
    } catch (e) {
      tratarErro(e);
    } finally {
      carregando = false;
    }
  }
  function irPara(p: number) {
    pagina = p;
    carregar();
  }

  async function exportar() {
    const r = await executar('campanha_base_exportar', { filtros: filtrosDaTela(), ordem });
    if (r) {
      toast.ok(`${inteiro(r.linhas)} empresa(s) exportada(s) para ${r.arquivo}`);
      if (noDesktop) executar('sistema_abrir_pasta', { caminho: r.arquivo });
    }
  }

  function criarCampanha() {
    filtrosDaBase.filtros = { ...filtrosDaTela(), excluir_clientes: true, excluir_outras_campanhas: true, manter_punidas: false };
    ir('/campanhas/nova?da_base=1');
  }

  const alternar = (l: string[], x: string) => (l.includes(x) ? l.filter((y) => y !== x) : [...l, x]);
  const paginas = $derived(lista ? Math.max(1, Math.ceil(lista.total / lista.por_pagina)) : 1);
  /** Anos desde a abertura. */
  const idade = (d: string | null | undefined) => (d ? Math.floor((Date.now() - new Date(d).getTime()) / 31_557_600_000) : null);
</script>

<MoldeLista titulo="Base da Receita" semFicha bind:busca={nome} dicaBusca="Buscar pelo nome da empresa"
  explicacao="As empresas da base local da Receita com os filtros da campanha. Exporte a lista ou crie a campanha com os mesmos filtros.">
  {#snippet numeros()}
    <section class="card space-y-3 p-4" data-filtros-base>
      <div class="flex items-center gap-2">
        <div class="rotulo">Estados</div>
        <div class="flex flex-wrap gap-1">
          {#each UFS.filter((u) => importadas.includes(u)) as uf (uf)}
            <button type="button" class="w-10 rounded border py-1 t-legenda font-medium {ufs.includes(uf) ? 'border-acento bg-acento text-sobre-cor' : 'border-borda text-texto-2'}"
              onclick={() => (ufs = alternar(ufs, uf))} data-uf={uf}>{uf}</button>
          {:else}
            <span class="t-legenda text-texto-2">Nenhum estado importado. Importe em Configurações › Base da Receita.</span>
          {/each}
        </div>
        <button type="button" class="btn btn-sm btn-fantasma ml-auto" onclick={() => (verFiltros = !verFiltros)}>{verFiltros ? 'Esconder os filtros' : 'Mostrar os filtros'}</button>
      </div>
      {#if verFiltros}
        {#if setores.length}
          <div>
            <div class="rotulo">Setores <span class="font-normal text-texto-3">(nenhum marcado = todas as atividades)</span></div>
            <div class="mt-1 flex flex-wrap gap-1.5">
              {#each setores as s (s.id)}
                <button type="button" class="rounded-full border px-2.5 py-0.5 t-legenda {setoresIds.includes(s.id) ? 'border-acento bg-acento-suave text-acento' : 'border-borda text-texto-2'}"
                  onclick={() => (setoresIds = setoresIds.includes(s.id) ? setoresIds.filter((x) => x !== s.id) : [...setoresIds, s.id])}>{s.nome}</button>
              {/each}
            </div>
          </div>
        {/if}
        <div class="flex flex-wrap gap-3 t-texto">
          {#each Object.entries(PORTES) as [k, v] (k)}
            <label class="flex items-center gap-1.5"><input type="checkbox" checked={portes.includes(k)} onchange={() => (portes = alternar(portes, k))} />{v}</label>
          {/each}
          <label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={soMatriz} /> Só matrizes</label>
          <label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={tirarIndividual} /> Tirar MEI e empresário individual</label>
        </div>
        <PerfilEmpresas bind:perfil faixas={faixasCapital} />
        <FiltroBases bind:bases={basesTem} bind:fora={basesFora} />
      {/if}
    </section>
  {/snippet}
  {#snippet filtros()}
    <select class="input w-64" aria-label="Ordem" bind:value={ordem} data-ordem-base>
      {#each ORDENS as [id, r] (id)}<option value={id}>{r}</option>{/each}
    </select>
  {/snippet}
  {#snippet outras()}<button class="btn" disabled={!lista?.total} onclick={exportar} data-exportar-base>Exportar CSV</button>{/snippet}
  {#snippet acao()}<button class="btn btn-primario" disabled={!ufs.length} onclick={criarCampanha} data-criar-campanha>Criar campanha com estes filtros</button>{/snippet}
  {#snippet resumo()}{lista ? `${inteiro(lista.total)} empresa(s)` : ''}{carregando ? ' · procurando…' : ''}{/snippet}
  {#if !ufs.length}
    <Vazio titulo="Escolha um estado" texto="A lista usa a base local da Receita dos estados importados." />
  {:else if !lista}
    <Carregando />
  {:else if !lista.empresas.length}
    <Vazio titulo="Nenhuma empresa com estes filtros" texto="Tire algum filtro ou mude os limites." />
  {:else}
    <div class="overflow-x-auto">
      <table class="tabela" data-lista-base>
        <thead><tr><th>Empresa</th><th>Cidade</th><th>Porte</th><th class="num">Capital social</th><th class="num">Idade</th><th class="num">Estab.</th><th>Contato</th></tr></thead>
        <tbody>
          {#each lista.empresas as e (e.cnpj)}
            <tr data-cnpj={e.cnpj}>
              <td class="t-legenda">
                <div class="font-medium">{e.nome_fantasia || e.razao_social}</div>
                <div class="text-texto-3">{cnpj(e.cnpj)}{e.matriz ? '' : ' · filial'}{e.cnae ? ` · ${e.cnae}` : ''}</div>
              </td>
              <td class="t-legenda">{e.cidade ?? ''}/{e.uf}<div class="text-texto-3">{e.bairro ?? ''}</div></td>
              <td class="t-legenda whitespace-nowrap">{PORTES[e.porte ?? ''] ?? 'Não informado'}</td>
              <td class="num t-legenda whitespace-nowrap">{e.capital ? `R$ ${inteiro(Math.round(e.capital))}` : '—'}<div class="text-texto-3">{faixaDe(e.capital, faixasCapital) ?? ''}</div></td>
              <td class="num t-legenda whitespace-nowrap">{idade(e.abertura) ?? '—'} anos<div class="text-texto-3">{data(e.abertura)}</div></td>
              <td class="num t-legenda">{e.estabelecimentos}</td>
              <td class="t-legenda">{[e.telefone1, e.telefone2].filter(Boolean).map((t) => telefone(t)).join(' · ')}<div class="text-texto-3">{e.email ?? ''}</div></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <div class="mt-3 flex items-center justify-end gap-2 t-legenda" data-paginas>
      <button class="btn btn-sm" disabled={pagina <= 1} onclick={() => irPara(pagina - 1)}>Anterior</button>
      <span>Página {pagina} de {inteiro(paginas)}</span>
      <button class="btn btn-sm" disabled={pagina >= paginas} onclick={() => irPara(pagina + 1)} data-proxima>Próxima</button>
    </div>
  {/if}
</MoldeLista>
