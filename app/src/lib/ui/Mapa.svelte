<script lang="ts">
  // O mapa dos clientes (Eng CRM 2.41 e Eng ERP 1.3, ADR 0048), o mesmo nos dois programas: o fundo
  // do OpenStreetMap (precisa de internet) e um círculo por cliente, na cor do grupo (cliente,
  // fornecedor, contato de campanha…). Círculo cheio = achado pelo endereço; tracejado = centro da
  // cidade (o endereço ainda não foi procurado ou não foi achado). Clicar mostra o nome, a cidade e
  // "Abrir", que vai para a ficha. As posições vêm prontas do servidor (`eng_geo`); aqui só o desenho.
  // o Leaflet só é carregado quando o mapa aparece (ele mexe em `window` ao ser importado, o que
  // quebrava os testes da tabela de rotas, que importam todas as telas sem navegador)
  import type * as Leaflet from 'leaflet';
  import 'leaflet/dist/leaflet.css';
  import { onDestroy, onMount } from 'svelte';

  /** Um ponto (o `MarcadorMapa` do servidor, igual nos dois programas). */
  export interface Marcador {
    id: number;
    nome: string;
    detalhe: string;
    grupo: string;
    rota: string;
    lat: number;
    lon: number;
    precisao: 'endereco' | 'cidade';
  }

  let {
    marcadores,
    cores,
    altura = '70vh',
  }: {
    marcadores: Marcador[];
    /** grupo → cor (CSS) */
    cores: Record<string, string>;
    altura?: string;
  } = $props();

  let caixa: HTMLDivElement;
  let L: typeof Leaflet | null = null;
  let mapa: Leaflet.Map | null = null;
  let camada: Leaflet.LayerGroup | null = null;
  let enquadrado = false;

  /** Texto seguro para o balão (o nome vem do cadastro). */
  const seguro = (t: string) => t.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

  onMount(async () => {
    L = (await import('leaflet')).default;
    // o Brasil inteiro até chegarem os pontos
    mapa = L.map(caixa, { zoomControl: true, attributionControl: true }).setView([-15.8, -47.9], 4);
    L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
      maxZoom: 19,
      attribution: '&copy; <a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noreferrer">OpenStreetMap</a>',
    }).addTo(mapa);
    camada = L.layerGroup().addTo(mapa);
    desenhar(marcadores);
  });
  onDestroy(() => mapa?.remove());

  /** Põe os pontos; na primeira vez com pontos, enquadra todos. */
  function desenhar(l: Marcador[]) {
    if (!L || !mapa || !camada) return;
    camada.clearLayers();
    for (const m of l) {
      const cor = cores[m.grupo] ?? '#64748b';
      const exato = m.precisao === 'endereco';
      L.circleMarker([m.lat, m.lon], {
        radius: 7,
        color: cor,
        weight: 2,
        dashArray: exato ? undefined : '3 3',
        fillColor: cor,
        fillOpacity: exato ? 0.75 : 0.2,
      })
        .bindPopup(
          `<b>${seguro(m.nome)}</b><br><span style="color:#64748b">${seguro(m.detalhe)}</span>` +
            (exato ? '' : '<br><i style="color:#64748b">no centro da cidade</i>') +
            `<br><a href="#${m.rota}">Abrir</a>`,
        )
        .addTo(camada);
    }
    if (!enquadrado && l.length) {
      mapa.fitBounds(L.latLngBounds(l.map((m) => [m.lat, m.lon] as [number, number])).pad(0.15), { maxZoom: 13 });
      enquadrado = true;
    }
  }
  $effect(() => desenhar(marcadores));

  /** Enquadra todos os pontos de novo (botão da tela). */
  export function enquadrar() {
    enquadrado = false;
    desenhar(marcadores);
  }
</script>

<div bind:this={caixa} class="mapa w-full rounded-[2px] border border-borda" style="height: {altura}"></div>

<style>
  /* no tema escuro, o fundo do mapa escurece junto (os pontos não) */
  :global(:root.dark) .mapa :global(.leaflet-tile-pane) {
    filter: invert(1) hue-rotate(180deg) brightness(0.9) contrast(0.9);
  }
  .mapa :global(.leaflet-popup-content) {
    font-size: 12px;
    line-height: 1.5;
  }
</style>
