<script lang="ts">
  // O lugar da obra na ficha (fase 22): o mapa e o satélite com o ponto (F22-R01), a data da foto (F22-R02), a
  // troca de fornecedor (F22-R03), as fotos antigas (F22-R04) e os dados públicos do lugar (F22-R05).
  // A ficha abre com o que está guardado (sem internet); "Atualizar dados" consulta as fontes de novo.
  import { abrirLink, chamar, tratarErro } from '../../api';
  import type { CamadaSatelite, ConfigSatelite, FotoSatelite, LugarDaObra } from '../../gerado/api';
  import { data as dataBr, dataHora, inteiro } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Icone from '$lib/ui/Icone.svelte';
  import MapaDaObra from './MapaDaObra.svelte';
  import { detalheDaFoto, linksExternos, miniatura, textoDaData, tipoPredio } from './lugar';

  let { obraId, onponto }: { obraId: number; /** o ponto mudou: a ficha põe o ponto novo no cadastro sem perder o que está editando */ onponto?: (p: [number, number]) => void } = $props();

  let lugar = $state<LugarDaObra | null>(null);
  let config = $state<ConfigSatelite | null>(null);
  let modo = $state<'mapa' | 'satelite'>('satelite');
  let fornecedor = $state('esri');
  let camada = $state<CamadaSatelite | null>(null);
  let antiga = $state<FotoSatelite | null>(null);
  let camadaAntiga = $state<CamadaSatelite | null>(null);
  let marcando = $state(false);
  let ocupado = $state<'' | 'atualizar' | 'antigas'>('');
  let erroSatelite = $state('');

  // os fornecedores que dá para usar agora: o Esri sempre; os outros, com a chave guardada
  const usaveis = $derived(config?.fornecedores.filter((f) => !f.chave_obrigatoria || f.tem_chave) ?? []);
  const ponto = $derived((lugar?.ponto as [number, number] | null | undefined) ?? null);

  $effect(() => {
    const id = obraId;
    chamar('obra_lugar', { obra_id: id }).then((l) => (lugar = l), tratarErro);
    chamar('obra_satelite_config', {}).then((c) => {
      config = c;
      fornecedor = c.fornecedores.some((f) => f.codigo === c.fornecedor && (!f.chave_obrigatoria || f.tem_chave)) ? c.fornecedor : 'esri';
    }, tratarErro);
  });

  // a camada do fornecedor escolhido; um fornecedor com erro não trava a ficha: aviso e o mapa (F22-R03)
  $effect(() => {
    const f = fornecedor;
    erroSatelite = '';
    chamar('obra_satelite', { fornecedor: f, obra_id: obraId }).then(
      (c) => (camada = c),
      (e) => {
        camada = null;
        erroSatelite = e?.mensagem ?? String(e);
      },
    );
  });

  async function atualizar() {
    ocupado = 'atualizar';
    try {
      const tinhaPonto = !!lugar?.ponto;
      lugar = await chamar('obra_lugar_atualizar', { obra_id: obraId });
      if (!tinhaPonto && lugar.ponto) onponto?.(lugar.ponto as [number, number]);
    } catch (e) {
      tratarErro(e);
    }
    ocupado = '';
  }

  async function buscarAntigas() {
    ocupado = 'antigas';
    try {
      lugar = await chamar('obra_lugar_antigas', { obra_id: obraId });
      toast.ok(lugar.antigas.length ? `${lugar.antigas.length} foto(s) de datas diferentes` : 'O arquivo não tem fotos antigas deste ponto');
    } catch (e) {
      tratarErro(e);
    }
    ocupado = '';
  }

  /** Mostra uma foto antiga no mapa (de novo no mesmo botão volta para a atual). */
  async function verAntiga(f: FotoSatelite) {
    if (antiga?.versao === f.versao || f.versao == null) {
      antiga = null;
      camadaAntiga = null;
      return;
    }
    camadaAntiga = await chamar('obra_satelite', { versao: f.versao }).catch((e) => (tratarErro(e), null));
    antiga = camadaAntiga ? f : null;
    modo = 'satelite';
  }

  /** F22-R01: o clique no mapa marca o ponto (gravado com auditoria). */
  async function marcar(lat: number, lon: number) {
    marcando = false;
    try {
      lugar = await chamar('obra_lugar_ponto', { obra_id: obraId, lat, lon });
      antiga = null;
      camadaAntiga = null;
      toast.ok('Ponto da obra gravado. Clique em "Atualizar dados" para ler a foto e os dados do lugar novo.');
      if (lugar.ponto) onponto?.(lugar.ponto as [number, number]);
    } catch (e) {
      tratarErro(e);
    }
  }

  const p = $derived(lugar?.publicos);
</script>

<section class="t-cartao space-y-3" data-lugar-da-obra>
  <div class="flex flex-wrap items-center gap-2">
    <h2 class="mr-auto font-semibold">Onde fica</h2>
    <!-- mapa ou satélite -->
    <div class="flex rounded-[2px] border border-borda" role="group" aria-label="Fundo do mapa">
      {#each [['mapa', 'Mapa'], ['satelite', 'Satélite']] as [m, r] (m)}
        <button class="btn btn-sm border-0 {modo === m ? 'btn-primario' : 'btn-fantasma'}" data-modo={m} aria-pressed={modo === m}
          onclick={() => (modo = m as 'mapa' | 'satelite')}>{r}</button>
      {/each}
    </div>
    {#if usaveis.length > 1}
      <select class="input w-auto" bind:value={fornecedor} data-fornecedor title="Fornecedor da imagem de satélite">
        {#each usaveis as f (f.codigo)}<option value={f.codigo}>{f.nome}</option>{/each}
      </select>
    {/if}
    <button class="btn btn-sm" class:btn-primario={marcando} onclick={() => (marcando = !marcando)} data-marcar
      title="Clique no mapa no lugar certo da obra">
      <Icone nome="mapa" tamanho={13} />{marcando ? 'Clique no mapa…' : ponto ? 'Acertar o ponto' : 'Marcar o ponto'}
    </button>
    <button class="btn btn-sm" disabled={!!ocupado} onclick={atualizar} data-atualizar-lugar>
      <Icone nome="recarregar" tamanho={13} />{ocupado === 'atualizar' ? 'Consultando…' : 'Atualizar dados'}
    </button>
  </div>

  {#if lugar}
    <MapaDaObra {ponto} {modo} {marcando} onmarcar={marcar} satelite={camadaAntiga ?? camada} />
    <!-- F22-R02: a data da foto, sempre embaixo do satélite -->
    {#if modo === 'satelite'}
      <p class="t-legenda {antiga ? 'font-semibold text-acento' : 'text-texto-2'}" data-data-da-foto>
        {#if erroSatelite && !antiga}<span class="text-perigo">{erroSatelite}. Mostrando o mapa.</span>
        {:else}{textoDaData(camada, lugar.foto, antiga)}{/if}
      </p>
    {/if}
    {#if !ponto}
      <p class="t-legenda text-texto-3">A obra ainda não tem o ponto. "Atualizar dados" procura o endereço; ou clique em "Marcar o ponto".</p>
    {:else}
      <div class="flex flex-wrap items-center gap-2 t-legenda">
        <span class="text-texto-3">Abrir em:</span>
        {#each linksExternos(ponto[0], ponto[1]) as l (l.nome)}
          <button class="link" onclick={() => abrirLink(l.url)}>{l.nome}</button>
        {/each}
        <span class="ml-auto font-mono text-texto-3">{ponto[0].toFixed(6)}, {ponto[1].toFixed(6)}</span>
      </div>
    {/if}

    <!-- F22-R04: as fotos antigas, uma por data -->
    <div class="border-t border-borda pt-3" data-fotos-antigas>
      <div class="mb-2 flex items-center gap-2">
        <h3 class="mr-auto t-legenda font-semibold text-texto-2">Fotos de satélite do lugar ao longo do tempo</h3>
        {#if lugar.antigas_em}<span class="t-legenda text-texto-3">buscadas em {dataHora(lugar.antigas_em)}</span>{/if}
        <button class="btn btn-sm" disabled={!ponto || !!ocupado} onclick={buscarAntigas} data-buscar-antigas>
          {ocupado === 'antigas' ? 'Buscando… (até 1 minuto)' : lugar.antigas_em ? 'Buscar de novo' : 'Buscar fotos antigas'}
        </button>
      </div>
      {#if lugar.antigas.length && ponto}
        <div class="flex gap-2 overflow-x-auto pb-1">
          {#each lugar.antigas as f (f.versao)}
            <button class="w-28 shrink-0 overflow-hidden rounded-[4px] border text-left {antiga?.versao === f.versao ? 'border-acento' : 'border-borda hover:border-borda-forte'}"
              data-foto-antiga={f.data} title={detalheDaFoto(f)} onclick={() => verAntiga(f)}>
              <img class="block h-28 w-28 object-cover" src={miniatura(f.versao ?? 0, ponto[0], ponto[1])} alt="Foto de satélite de {dataBr(f.data ?? null)}" loading="lazy" />
              <div class="px-1.5 py-1 t-legenda font-semibold">{dataBr(f.data ?? null)}</div>
            </button>
          {/each}
        </div>
      {:else if lugar.antigas_em}
        <p class="t-legenda text-texto-3">O arquivo do Esri não tem fotos antigas deste ponto.</p>
      {/if}
    </div>

    <!-- F22-R05: os dados públicos do lugar -->
    <div class="border-t border-borda pt-3" data-dados-publicos>
      <h3 class="mb-2 t-legenda font-semibold text-texto-2">Dados públicos do lugar
        {#if lugar.consultado_em}<span class="font-normal text-texto-3"> · consultados em {dataHora(lugar.consultado_em)}</span>{/if}</h3>
      {#if p?.municipio || p?.altitude_m != null || p?.endereco_osm || p?.predio || p?.obras_federais}
        <dl class="grid grid-cols-[max-content_1fr] gap-x-4 gap-y-1 t-legenda">
          {#if p?.municipio}
            <dt class="text-texto-3">Município (IBGE)</dt>
            <dd>{p.municipio.nome}{p.municipio.uf ? ` (${p.municipio.uf})` : ''} · código {p.municipio.codigo}{p.municipio.mesorregiao ? ` · ${p.municipio.mesorregiao}` : ''}</dd>
            {#if p.municipio.populacao}<dt class="text-texto-3">População</dt><dd>{inteiro(p.municipio.populacao)} habitantes (Censo {p.municipio.ano_censo})</dd>{/if}
          {/if}
          {#if p?.altitude_m != null}<dt class="text-texto-3">Altitude do terreno</dt><dd>{Math.round(p.altitude_m)} m (SRTM 30 m)</dd>{/if}
          {#if p?.endereco_osm}<dt class="text-texto-3">Endereço do ponto</dt><dd>{p.endereco_osm} <span class="text-texto-3">(OpenStreetMap)</span></dd>{/if}
          <!-- fase 23: o prédio no ponto (F23-R08), as obras federais da cidade (F23-R01) e os diários que citam o CNO (F23-R02) -->
          {#if p?.predio}
            <dt class="text-texto-3">Prédio no ponto</dt>
            <dd data-predio>contorno de {inteiro(Math.round(p.predio.area_m2))} m² · {tipoPredio(p.predio.tipo)}{p.predio.andares ? ` · ${p.predio.andares} andar(es)` : ''}{p.predio.contem_o_ponto ? '' : ' · o prédio mais perto'}
              <button class="link" onclick={() => p?.predio && abrirLink(p.predio.link)}>ver no mapa</button></dd>
          {/if}
          {#if p?.obras_federais && p.obras_federais[0] > 0}
            <dt class="text-texto-3">Obras federais na cidade</dt>
            <dd data-obras-federais>{p.obras_federais[0]} em execução (Obrasgov.br)
              <ul class="mt-0.5 list-disc pl-4">
                {#each p.obras_federais[1].slice(0, 5) as o (o.id)}
                  <li><button class="link text-left" onclick={() => abrirLink(o.link)}>{o.nome}</button>{o.executor ? ` · ${o.executor}` : ''}</li>
                {/each}
              </ul></dd>
          {/if}
          {#if p?.diarios && p.diarios[0] > 0}
            <dt class="text-texto-3">Diários oficiais</dt>
            <dd data-diarios>{p.diarios[0]} citam o CNO da obra (Querido Diário)
              <ul class="mt-0.5 list-disc pl-4">
                {#each p.diarios[1] as m (m.url)}<li><button class="link text-left" onclick={() => abrirLink(m.url)}>{m.cidade}/{m.uf}, {dataBr(m.data ?? null)}</button>{m.trecho ? `: ${m.trecho}` : ''}</li>{/each}
              </ul></dd>
          {/if}
          <!-- fase 24 (F24-R07): os atos do Diário Oficial de Juiz de Fora que citam o CNO -->
          {#if p?.atos_jf?.length}
            <dt class="text-texto-3">Diário de Juiz de Fora</dt>
            <dd data-atos-jf>{p.atos_jf.length} ato(s) citam o CNO da obra
              <ul class="mt-0.5 list-disc pl-4">
                {#each p.atos_jf.slice(0, 5) as a (a.url)}<li><button class="link text-left" onclick={() => abrirLink(a.url)}>{dataBr(a.data ?? null)}, {a.tipo}</button>: {a.trecho}</li>{/each}
              </ul></dd>
          {/if}
        </dl>
      {:else}
        <p class="t-legenda text-texto-3">Ainda não consultados. Clique em "Atualizar dados".</p>
      {/if}
      {#if lugar.avisos.length}
        <ul class="mt-2 list-disc pl-5 t-legenda text-alerta" data-avisos-lugar>
          {#each lugar.avisos as a (a)}<li>{a}</li>{/each}
        </ul>
      {/if}
    </div>
  {/if}
</section>
