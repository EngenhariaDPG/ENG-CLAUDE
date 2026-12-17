<script lang="ts">
  // O mapa das obras: as do filtro escolhido, na cor do estado. Clicar numa obra abre o balão com "Abrir" e "Pôr na
  // rota". Quando o Denys pede "Acertar o ponto" na ficha, o próximo clique no mapa grava o lugar da obra.
  import { toast } from '$lib/toast.svelte';
  import { chamar, tratarErro } from '../api';
  import type { Config, Filtro, Obra } from '../gerado/api';
  import { app } from '../estado.svelte';
  import MapaObras from '../MapaObras.svelte';
  import FiltroArea from '../FiltroArea.svelte';
  import { ABAS, COR, NOME_ESTADO, alternar, recorteDo } from '../obras';

  let { onabrir }: { onabrir: (o: Obra) => void } = $props();

  let filtro = $state<Filtro>('nao_visitadas');
  let obras = $state<Obra[]>([]);
  let cfg = $state<Config | null>(null);
  let mapa: MapaObras | undefined = $state();

  async function carregar() {
    try {
      [obras, cfg] = await Promise.all([chamar('obras_listar', { filtro, area: recorteDo(app.tamanho, app.faixas), pessoa: app.pessoa }).then((l) => l.obras), chamar('config_ler')]);
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void filtro;
    void app.versao;
    void app.tamanho;
    void app.faixas;
    void app.pessoa;
    carregar();
  });
  // a obra pedida pela ficha ("Ver no mapa"), assim que o mapa existe
  $effect(() => {
    if (mapa && app.focar && obras.length) {
      mapa.mostrar(app.focar);
      app.focar = null;
    }
  });

  async function ponto(lat: number, lon: number) {
    const o = app.acertando;
    if (!o) return;
    try {
      await chamar('obra_acertar_ponto', { cno: o.cno, lat, lon });
      toast.ok('Ponto da obra acertado');
      app.acertando = null;
      app.versao++;
    } catch (e) {
      tratarErro(e);
    }
  }
  const semPonto = $derived(obras.filter((o) => o.lat == null).length);
</script>

<div class="space-y-3 px-6 py-5" data-tela-mapa>
  <div>
    <h1 class="t-pagina font-semibold">Mapa</h1>
    <p class="t-texto text-texto-2">As obras no mapa. Círculo tracejado = centro da cidade (o endereço não foi achado: acerte pela ficha).</p>
  </div>
  <div class="flex flex-wrap items-center gap-3">
    <select class="input w-56" bind:value={filtro} aria-label="Quais obras" data-filtro-mapa>
      {#each ABAS as a (a.id)}<option value={a.id}>{a.rotulo}</option>{/each}
    </select>
    <FiltroArea />
    <div class="flex flex-wrap gap-3 t-legenda text-texto-2">
      {#each ['a_visitar', 'visitada', 'interesse', 'descartada'] as const as e (e)}
        <span class="inline-flex items-center gap-1.5"><span class="inline-block h-2.5 w-2.5 rounded-full" style:background={COR[e]}></span>{NOME_ESTADO[e]}</span>
      {/each}
    </div>
    <span class="t-legenda text-texto-3">{obras.length} obra(s){semPonto ? ` · ${semPonto} sem ponto` : ''}</span>
    <button class="btn btn-primario ml-auto" disabled={!app.selecionadas.length} onclick={() => (app.tela = 'rotas')}>
      Montar a rota{app.selecionadas.length ? ` (${app.selecionadas.length})` : ''}
    </button>
  </div>
  {#if app.acertando}
    <div class="flex items-center gap-3 rounded-[2px] border border-acento/40 bg-acento-suave/50 px-3 py-2 t-texto" data-acertando>
      Clique no mapa onde fica a obra <b>{app.acertando.nome ?? app.acertando.cno}</b>.
      <button class="btn btn-sm ml-auto" onclick={() => (app.acertando = null)}>Cancelar</button>
    </div>
  {/if}
  <MapaObras bind:this={mapa} {obras} selecionadas={app.selecionadas} partida={cfg?.partida ?? null} altura="calc(100vh - 15rem)"
    escolherPonto={!!app.acertando} onponto={ponto} {onabrir}
    onescolher={(o) => (app.selecionadas = alternar(app.selecionadas, o.cno))} />
</div>
