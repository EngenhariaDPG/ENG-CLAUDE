<script lang="ts">
  // A lista das obras (no molde de lista do Eng): as abas são os filtros (todas, novas, a visitar, visitadas, com
  // interesse, descartadas, saíram da base), a busca acha nome, construtora, endereço, CNPJ e número do CNO. A caixa
  // de cada linha escolhe a obra para a rota; clicar na linha abre a ficha.
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { data } from '$lib/formato';
  import { chamar, tratarErro } from '../api';
  import type { Filtro, ListaObras, Obra } from '../gerado/api';
  import { app } from '../estado.svelte';
  import FiltroArea from '../FiltroArea.svelte';
  import { ABAS, COR, NOME_ESTADO, NOME_SITUACAO, alternar, area, estadoDa, faixaDa, pessoaDa, recorteDo } from '../obras';

  let { onabrir }: { onabrir: (o: Obra) => void } = $props();

  let lista = $state<ListaObras | null>(null);
  let aba = $state<string>('todas');
  let busca = $state('');

  async function carregar() {
    try {
      lista = await chamar('obras_listar', { filtro: aba as Filtro, busca: busca || null, area: recorteDo(app.tamanho, app.faixas), pessoa: app.pessoa, ordem: app.ordem });
    } catch (e) {
      tratarErro(e);
    }
  }
  // recarrega quando a aba muda ou quando as obras mudam (atualização, marcação)
  $effect(() => {
    void aba;
    void app.versao;
    void app.tamanho;
    void app.ordem;
    void app.pessoa;
    void app.faixas;
    carregar();
  });

  const abas = $derived(ABAS.map((a) => ({ ...a, contagem: Number(lista?.contagens.find((c) => c.filtro === a.id)?.n ?? 0) })));
  const todasEscolhidas = $derived(!!lista?.obras.length && lista.obras.every((o) => app.selecionadas.includes(o.cno)));

  function escolherTodas() {
    const cnos = lista?.obras.map((o) => o.cno) ?? [];
    app.selecionadas = todasEscolhidas
      ? app.selecionadas.filter((c) => !cnos.includes(c))
      : [...app.selecionadas, ...cnos.filter((c) => !app.selecionadas.includes(c))].slice(0, 60);
  }
</script>

<MoldeLista titulo="Obras" bind:busca bind:aba {abas} onbuscar={carregar}
  explicacao="As obras do Cadastro Nacional de Obras nas suas cidades. Marque as que vai visitar e monte a rota."
  dicaBusca="Buscar obra, construtora, endereço ou CNPJ">
  {#snippet filtros()}<FiltroArea comOrdem />{/snippet}
  {#snippet acao()}
    <button class="btn btn-primario" disabled={!app.selecionadas.length} onclick={() => (app.tela = 'rotas')} data-montar-rota>
      Montar a rota{app.selecionadas.length ? ` (${app.selecionadas.length})` : ''}
    </button>
  {/snippet}
  {#snippet resumo()}{lista ? `${lista.obras.length.toLocaleString('pt-BR')} obra(s)` : ''}{/snippet}
  {#if !lista}
    <Carregando />
  {:else if !lista.obras.length}
    <Vazio titulo="Nenhuma obra aqui"
      texto={app.base?.obras ? 'Mude a busca ou a aba.' : 'Escolha as cidades em Configurações e clique em Atualizar a base.'} />
  {:else}
    <!-- no celular, um cartão por obra (a tabela não cabe na largura) -->
    <div class="space-y-2 sm:hidden" data-lista-celular>
      {#each lista.obras as o (o.cno)}
        {@const est = estadoDa(o)}
        <div class="card flex cursor-pointer gap-3 p-3" onclick={() => onabrir(o)} onkeydown={(e) => e.key === 'Enter' && onabrir(o)} role="button" tabindex="0" data-cartao-obra={o.cno}>
          <input type="checkbox" class="mt-1 h-5 w-5 shrink-0" aria-label="Pôr na rota" checked={app.selecionadas.includes(o.cno)}
            onclick={(e) => e.stopPropagation()} onchange={() => (app.selecionadas = alternar(app.selecionadas, o.cno))} />
          <div class="min-w-0 flex-1 t-legenda">
            <div class="font-medium text-texto">{o.nome ?? 'Obra sem nome'}</div>
            <div class="text-texto-2"><span class="mr-1 rounded-[2px] border border-borda px-1 font-mono">{pessoaDa(o)}</span>{o.empresa ?? 'Pessoa física'}</div>
            <div class="mt-1">{o.endereco ?? '—'}</div>
            <div class="text-texto-2">{o.municipio ?? ''}{o.uf ? `/${o.uf}` : ''}{o.aproximado ? ' · no mapa, o centro da cidade' : ''}</div>
            <div class="mt-1 flex flex-wrap items-center gap-x-3 text-texto-2">
              <span class="inline-flex items-center gap-1.5 text-texto"><span class="inline-block h-2 w-2 rounded-full" style:background={COR[est]}></span>{NOME_ESTADO[est]}</span>
              <span>{area(o)}{faixaDa(o.area, app.faixas) ? ` · ${faixaDa(o.area, app.faixas)}` : ''}</span>
              <span>início {data(o.data_inicio)}</span>
            </div>
          </div>
        </div>
      {/each}
    </div>
    <div class="hidden overflow-x-auto sm:block">
      <table class="tabela" data-lista-obras>
        <thead>
          <tr>
            <th class="w-8"><input type="checkbox" aria-label="Escolher todas" checked={todasEscolhidas} onchange={escolherTodas} /></th>
            <th>Obra</th><th>Endereço</th><th>Início</th><th class="num">Área</th><th>Situação</th>
          </tr>
        </thead>
        <tbody>
          {#each lista.obras as o (o.cno)}
            {@const est = estadoDa(o)}
            <tr class="cursor-pointer" onclick={() => onabrir(o)} data-obra={o.cno}>
              <td onclick={(e) => e.stopPropagation()}>
                <input type="checkbox" aria-label="Pôr na rota" checked={app.selecionadas.includes(o.cno)}
                  onchange={() => (app.selecionadas = alternar(app.selecionadas, o.cno))} data-escolher />
              </td>
              <td class="t-legenda">
                <div class="font-medium text-texto">{o.nome ?? 'Obra sem nome'}</div>
                <div class="text-texto-2"><span class="mr-1 rounded-[2px] border border-borda px-1 font-mono" title={pessoaDa(o) === 'PJ' ? 'Pessoa jurídica' : 'Pessoa física'} data-pessoa-obra>{pessoaDa(o)}</span>{o.empresa ?? 'Pessoa física'}</div>
              </td>
              <td class="t-legenda">
                <div>{o.endereco ?? '—'}</div>
                <div class="text-texto-2">{o.municipio ?? ''}{o.uf ? `/${o.uf}` : ''}{o.aproximado ? ' · no mapa, o centro da cidade' : ''}</div>
              </td>
              <td class="t-legenda whitespace-nowrap">{data(o.data_inicio)}</td>
              <td class="num t-legenda whitespace-nowrap">{area(o)}<div class="text-texto-2">{faixaDa(o.area, app.faixas) ?? ''}</div></td>
              <td class="t-legenda whitespace-nowrap">
                <span class="inline-flex items-center gap-1.5"><span class="inline-block h-2 w-2 rounded-full" style:background={COR[est]}></span>{NOME_ESTADO[est]}</span>
                <div class="text-texto-2">{NOME_SITUACAO[o.situacao]}{o.marcacao.data_visita ? ` · visita ${data(o.marcacao.data_visita)}` : ''}</div>
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</MoldeLista>
