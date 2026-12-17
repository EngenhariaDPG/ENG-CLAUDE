<script lang="ts">
  // As rotas: à esquerda, a rota nova (as obras escolhidas na lista ou no mapa) e as rotas salvas; à direita, a rota
  // aberta, com as paradas na ordem, a distância em linha reta, o mapa com o caminho e "Abrir no Google Maps" (um
  // botão por trecho de até 10 obras). Cada parada pode ser marcada como visitada ali mesmo.
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { dataHora } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import { abrirLink, chamar, tratarErro } from '../api';
  import type { Config, Obra, Rota, RotaPronta } from '../gerado/api';
  import { app } from '../estado.svelte';
  import MapaObras from '../MapaObras.svelte';
  import { COR, NOME_ESTADO, estadoDa, mover } from '../obras';

  let { onabrir }: { onabrir: (o: Obra) => void } = $props();

  let rotas = $state<Rota[]>([]);
  let aberta = $state<RotaPronta | null>(null);
  let cfg = $state<Config | null>(null);
  let escolhidas = $state<Obra[]>([]);
  let nome = $state('');
  let apagar = $state(false);
  let mapa: MapaObras | undefined = $state();

  async function carregar() {
    try {
      [rotas, cfg, escolhidas] = await Promise.all([
        chamar('rotas_listar'),
        chamar('config_ler'),
        chamar('obras_listar', { filtro: 'todas' }).then((l) => app.selecionadas.map((c) => l.obras.find((o) => o.cno === c)).filter((o): o is Obra => !!o)),
      ]);
      if (app.rota) aberta = await chamar('rota_abrir', { id: app.rota });
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void app.versao;
    carregar();
  });

  /** Salva a rota (nova, com as escolhidas; ou a aberta, com a ordem mudada). */
  async function salvar(rota: Rota, ordenar: boolean) {
    try {
      aberta = await chamar('rota_salvar', { rota, ordenar });
      app.rota = aberta.rota.id;
      rotas = await chamar('rotas_listar');
      mapa?.enquadrar();
      return true;
    } catch (e) {
      tratarErro(e);
      return false;
    }
  }

  async function criar(ordenar: boolean) {
    const ok = await salvar({ id: 0, nome: nome.trim() || `Rota de ${new Date().toLocaleDateString('pt-BR')}`, obras: escolhidas.map((o) => o.cno) }, ordenar);
    if (ok) {
      toast.ok('Rota salva');
      app.selecionadas = [];
      escolhidas = [];
      nome = '';
    }
  }

  async function abrir(id: number) {
    app.rota = id;
    try {
      aberta = await chamar('rota_abrir', { id });
      mapa?.enquadrar();
    } catch (e) {
      tratarErro(e);
    }
  }

  /** Muda a ordem de uma parada e salva. */
  function reordenar(de: number, passo: -1 | 1) {
    if (!aberta) return;
    salvar({ ...aberta.rota, obras: mover(aberta.rota.obras, de, passo) }, false);
  }

  /** Marca ou desmarca a visita de uma parada (mantém o resto das marcações). */
  async function visitar(o: Obra) {
    try {
      await chamar('obra_marcar', { cno: o.cno, marcacao: { ...o.marcacao, visitada: !o.marcacao.visitada, data_visita: null } });
      if (aberta) aberta = await chamar('rota_abrir', { id: aberta.rota.id });
    } catch (e) {
      tratarErro(e);
    }
  }

  async function apagarRota() {
    if (!aberta) return;
    try {
      await chamar('rota_apagar', { id: aberta.rota.id });
      toast.ok('Rota apagada (as obras e as visitas ficam)');
      aberta = null;
      app.rota = 0;
      rotas = await chamar('rotas_listar');
    } catch (e) {
      tratarErro(e);
    }
  }
</script>

<div class="grid gap-5 px-6 py-5 lg:grid-cols-[22rem_1fr]" data-tela-rotas>
  <div class="space-y-4">
    <div>
      <h1 class="t-pagina font-semibold">Rotas</h1>
      <p class="t-texto text-texto-2">Escolha as obras na lista ou no mapa, salve a rota e abra no Google Maps.</p>
    </div>
    <section class="card space-y-2 p-3" data-rota-nova>
      <h2 class="t-cartao font-semibold">Rota nova</h2>
      {#if !escolhidas.length}
        <p class="t-legenda text-texto-2">Nenhuma obra escolhida. Marque a caixa das obras em Obras ou use "Pôr na rota" no mapa.</p>
      {:else}
        <ol class="space-y-1 t-legenda">
          {#each escolhidas as o, i (o.cno)}
            <li class="flex items-center gap-2"><span class="w-5 text-right text-texto-3">{i + 1}.</span><span class="truncate">{o.nome ?? o.cno}</span></li>
          {/each}
        </ol>
        <input class="input w-full" maxlength="80" bind:value={nome} placeholder="Nome (ex.: Terça, zona norte)" data-nome-rota />
        <div class="flex flex-wrap gap-2">
          <button class="btn btn-primario" onclick={() => criar(true)} data-salvar-rota>Salvar pela distância</button>
          <button class="btn" onclick={() => criar(false)}>Salvar nesta ordem</button>
          <button class="btn btn-fantasma" onclick={() => { app.selecionadas = []; escolhidas = []; }}>Limpar</button>
        </div>
        {#if !cfg?.partida}<p class="t-legenda text-texto-3">Sem ponto de saída (Configurações): a rota começa na primeira obra.</p>{/if}
      {/if}
    </section>
    <section class="space-y-1">
      <h2 class="t-cartao font-semibold">Rotas salvas</h2>
      {#each rotas as r (r.id)}
        <button class="flex w-full items-center justify-between rounded-[2px] px-2 py-1.5 text-left t-texto hover:bg-superficie-2 {aberta?.rota.id === r.id ? 'bg-superficie-2' : ''}"
          onclick={() => abrir(r.id)} data-rota={r.id}>
          <span class="truncate">{r.nome}</span><span class="shrink-0 t-legenda text-texto-3">{r.obras.length} obra(s)</span>
        </button>
      {:else}
        <p class="t-legenda text-texto-2">Nenhuma rota salva.</p>
      {/each}
    </section>
  </div>

  <div class="min-w-0 space-y-3">
    {#if !aberta}
      <Vazio titulo="Nenhuma rota aberta" texto="Salve uma rota nova ou abra uma das rotas salvas." />
    {:else}
      <div class="flex flex-wrap items-center gap-2">
        <div class="mr-auto">
          <h2 class="t-cartao font-semibold" data-rota-aberta>{aberta.rota.nome}</h2>
          <p class="t-legenda text-texto-2">{aberta.paradas.length} obra(s) · {aberta.km_linha_reta.toLocaleString('pt-BR')} km em linha reta{cfg?.partida ? ` saindo de ${cfg.partida.nome}` : ''} · criada em {dataHora(aberta.rota.criada_em)}</p>
        </div>
        {#each aberta.trechos as t (t.url)}
          <button class="btn btn-primario" onclick={() => abrirLink(t.url)} data-trecho>Abrir no Google Maps{aberta.trechos.length > 1 ? ` (${t.rotulo})` : ''}</button>
        {/each}
        <button class="btn" onclick={() => aberta && salvar(aberta.rota, true)}>Reordenar pela distância</button>
        <button class="btn btn-fantasma text-perigo" onclick={() => (apagar = true)}>Apagar</button>
      </div>
      <div class="grid gap-3 xl:grid-cols-[1fr_24rem]">
        <MapaObras bind:this={mapa} obras={aberta.paradas} rota={aberta.paradas} partida={cfg?.partida ?? null} altura="calc(100vh - 14rem)" {onabrir} />
        <ol class="space-y-1.5" data-paradas>
          {#each aberta.paradas as o, i (o.cno)}
            {@const est = estadoDa(o)}
            <li class="card flex items-start gap-2 p-2">
              <span class="w-6 shrink-0 text-right font-semibold t-texto">{i + 1}</span>
              <button class="min-w-0 flex-1 text-left" onclick={() => onabrir(o)}>
                <div class="truncate font-medium t-texto">{o.nome ?? o.cno}</div>
                <div class="truncate t-legenda text-texto-2">{o.endereco ?? o.municipio ?? ''}</div>
                <div class="t-legenda"><span class="inline-block h-2 w-2 rounded-full" style:background={COR[est]}></span> {NOME_ESTADO[est]}{o.aproximado ? ' · ponto aproximado' : ''}</div>
              </button>
              <div class="flex shrink-0 flex-col gap-1">
                <button class="btn btn-sm" title="Marcar a visita" onclick={() => visitar(o)} data-visitar>{o.marcacao.visitada ? 'Visitada ✓' : 'Visitei'}</button>
                <div class="flex gap-1">
                  <button class="btn btn-sm btn-fantasma" aria-label="Subir" disabled={i === 0} onclick={() => reordenar(i, -1)}>↑</button>
                  <button class="btn btn-sm btn-fantasma" aria-label="Descer" disabled={i === aberta.paradas.length - 1} onclick={() => reordenar(i, 1)}>↓</button>
                </div>
              </div>
            </li>
          {/each}
        </ol>
      </div>
    {/if}
  </div>
</div>

<Confirmar bind:aberto={apagar} titulo="Apagar a rota?" texto="As obras e as visitas marcadas ficam; só a rota sai." rotulo="Apagar" perigo onconfirmar={apagarRota} />
