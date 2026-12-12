<script lang="ts">
  // O mapa da ficha da obra (fase 22, F22-R01): o ponto da obra sobre o mapa do OpenStreetMap ou sobre a imagem de
  // satélite do fornecedor escolhido (F22-R03) ou de uma versão antiga do Esri (F22-R04). Com `marcando`, um clique
  // no mapa devolve o ponto novo (`onmarcar`); a tela grava.
  // O Leaflet só carrega quando o mapa aparece (como em `$lib/ui/Mapa.svelte`). O estilo dinâmico vai por `style:`
  // (CSSOM): o Tauri põe um nonce no CSP e recusa a etiqueta de estilo criada na hora (lição da fase 19).
  import type * as Leaflet from 'leaflet';
  import 'leaflet/dist/leaflet.css';
  import { onDestroy, onMount } from 'svelte';
  import type { CamadaSatelite } from '../../gerado/api';

  let {
    ponto,
    satelite,
    modo,
    marcando = false,
    onmarcar,
  }: {
    ponto: [number, number] | null;
    /** a camada de satélite em uso (do fornecedor ou antiga); nada = só o mapa */
    satelite: CamadaSatelite | null;
    modo: 'mapa' | 'satelite';
    marcando?: boolean;
    onmarcar?: (lat: number, lon: number) => void;
  } = $props();

  let caixa: HTMLDivElement;
  let L: typeof Leaflet | null = $state(null);
  let mapa: Leaflet.Map | null = null;
  let fundoMapa: Leaflet.TileLayer | null = null;
  let fundoSatelite: Leaflet.TileLayer | null = null;
  let marca: Leaflet.LayerGroup | null = null;
  let urlSatelite = '';

  onMount(async () => {
    L = (await import('leaflet')).default;
    const centro: [number, number] = ponto ?? [-15.8, -47.9];
    mapa = L.map(caixa, { zoomControl: true, attributionControl: true }).setView(centro, ponto ? 17 : 4);
    fundoMapa = L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
      maxZoom: 19,
      className: 'camada-osm',
      attribution: '&copy; <a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noreferrer">OpenStreetMap</a>',
    });
    marca = L.layerGroup().addTo(mapa);
    mapa.on('click', (e: Leaflet.LeafletMouseEvent) => {
      if (marcando) onmarcar?.(e.latlng.lat, e.latlng.lng);
    });
  });
  onDestroy(() => mapa?.remove());

  /** Troca o fundo: o mapa ou o satélite (refaz a camada quando o endereço muda). */
  function fundo(m: 'mapa' | 'satelite', s: CamadaSatelite | null) {
    if (!L || !mapa || !fundoMapa) return;
    if (s && s.url !== urlSatelite) {
      fundoSatelite?.remove();
      fundoSatelite = L.tileLayer(s.url, { maxZoom: s.zoom_maximo, attribution: s.atribuicao });
      urlSatelite = s.url;
    }
    const usarSatelite = m === 'satelite' && fundoSatelite;
    if (usarSatelite) {
      fundoMapa.remove();
      fundoSatelite!.addTo(mapa);
    } else {
      fundoSatelite?.remove();
      fundoMapa.addTo(mapa);
    }
  }
  $effect(() => fundo(modo, satelite));

  /** Põe o ponto da obra (um círculo com a cruz no meio, visível no mapa e no satélite) e centraliza nele. */
  function desenharPonto(p: [number, number] | null) {
    if (!L || !mapa || !marca) return;
    marca.clearLayers();
    if (!p) return;
    L.circleMarker(p, { radius: 14, color: '#f97316', weight: 3, fillOpacity: 0.08 }).addTo(marca);
    L.circleMarker(p, { radius: 3, color: '#f97316', weight: 2, fillColor: '#f97316', fillOpacity: 1 }).addTo(marca);
    mapa.setView(p, Math.max(mapa.getZoom(), 17));
  }
  $effect(() => {
    // `L` entra na conta: o ponto é desenhado de novo quando o Leaflet termina de carregar
    if (L) desenharPonto(ponto);
  });
</script>

<div bind:this={caixa} data-mapa-da-obra class="mapa-obra w-full rounded-[2px] border border-borda" class:marcando
  style:height="420px"></div>

<style>
  /* no tema escuro, só o mapa de ruas escurece; o satélite fica como é */
  :global(:root.dark) .mapa-obra :global(.camada-osm) {
    filter: invert(1) hue-rotate(180deg) brightness(0.9) contrast(0.9);
  }
  .marcando {
    cursor: crosshair;
  }
  .marcando :global(.leaflet-grab) {
    cursor: crosshair;
  }
</style>
