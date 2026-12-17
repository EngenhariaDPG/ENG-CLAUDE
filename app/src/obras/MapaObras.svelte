<script lang="ts">
  // O mapa do JF Obras (Leaflet, fundo do OpenStreetMap; precisa de internet para o fundo). Um círculo por obra, na
  // cor do estado (a visitar, visitada, com interesse, descartada); tracejado = centro da cidade (o endereço não foi
  // achado). A obra escolhida para a rota tem a borda branca grossa. Com `rota`, desenha o caminho com o número de
  // cada parada; com `escolherPonto`, um clique no mapa devolve o ponto (acertar a obra ou o ponto de saída).
  import type * as Leaflet from 'leaflet';
  import 'leaflet/dist/leaflet.css';
  import { onDestroy, onMount } from 'svelte';
  import type { Obra, Partida } from './gerado/api';
  import { COR, NOME_ESTADO, estadoDa } from './obras';

  let {
    obras,
    selecionadas = [],
    rota = [],
    partida = null,
    altura = '70vh',
    escolherPonto = false,
    onabrir,
    onescolher,
    onponto,
  }: {
    obras: Obra[];
    selecionadas?: string[];
    /** As paradas da rota, na ordem (desenha o caminho numerado). */
    rota?: Obra[];
    partida?: Partida | null;
    altura?: string;
    /** O próximo clique no mapa é um ponto (não abre nada). */
    escolherPonto?: boolean;
    onabrir?: (o: Obra) => void;
    onescolher?: (o: Obra) => void;
    onponto?: (lat: number, lon: number) => void;
  } = $props();

  let caixa: HTMLDivElement;
  let L: typeof Leaflet | null = null;
  let mapa: Leaflet.Map | null = null;
  let camada: Leaflet.LayerGroup | null = null;
  let enquadrado = false;

  /** Texto seguro para o balão. */
  const seguro = (t: string) => t.replace(/[&<>"']/g, (c) => `&#${c.charCodeAt(0)};`);

  onMount(async () => {
    L = (await import('leaflet')).default;
    mapa = L.map(caixa, { zoomControl: true }).setView([-15.8, -47.9], 4);
    L.tileLayer('https://tile.openstreetmap.org/{z}/{x}/{y}.png', {
      maxZoom: 19,
      attribution: '&copy; <a href="https://www.openstreetmap.org/copyright" target="_blank" rel="noreferrer">OpenStreetMap</a>',
    }).addTo(mapa);
    camada = L.layerGroup().addTo(mapa);
    mapa.on('click', (e: Leaflet.LeafletMouseEvent) => {
      if (escolherPonto) onponto?.(e.latlng.lat, e.latlng.lng);
    });
    desenhar();
  });
  onDestroy(() => mapa?.remove());

  /** O balão da obra, com os botões (feito em DOM para os cliques chegarem às funções da tela). */
  function balao(o: Obra): HTMLElement {
    const div = document.createElement('div');
    // sem atributo style (a política de segurança do programa recusa): só classes
    div.innerHTML = `<div class="font-semibold">${seguro(o.nome ?? 'Obra sem nome')}</div>
      <div>${seguro(o.empresa ?? 'Pessoa física')}</div>
      <div class="opacity-75">${seguro(NOME_ESTADO[estadoDa(o)])}${o.aproximado ? ' · ponto aproximado (centro da cidade)' : ''}</div>`;
    const botoes = document.createElement('div');
    botoes.className = 'mt-1.5 flex gap-1.5';
    const botao = (texto: string, acao: () => void) => {
      const b = document.createElement('button');
      b.textContent = texto;
      b.className = 'btn btn-sm';
      b.onclick = () => {
        mapa?.closePopup();
        acao();
      };
      botoes.appendChild(b);
    };
    botao('Abrir', () => onabrir?.(o));
    botao(selecionadas.includes(o.cno) ? 'Tirar da rota' : 'Pôr na rota', () => onescolher?.(o));
    div.appendChild(botoes);
    return div;
  }

  /** Desenha as obras, o caminho da rota e o ponto de saída; na primeira vez com pontos, enquadra todos. */
  function desenhar() {
    if (!L || !mapa || !camada) return;
    camada.clearLayers();
    const pontos: Leaflet.LatLngExpression[] = [];
    const posicao = new Map(rota.map((o, i) => [o.cno, i + 1]));
    for (const o of obras) {
      if (o.lat == null || o.lon == null) continue;
      const escolhida = selecionadas.includes(o.cno);
      const c = L.circleMarker([o.lat, o.lon], {
        radius: escolhida || posicao.has(o.cno) ? 9 : 7,
        color: escolhida ? '#ffffff' : COR[estadoDa(o)],
        weight: escolhida ? 3 : 2,
        dashArray: o.aproximado ? '3 3' : undefined,
        fillColor: COR[estadoDa(o)],
        fillOpacity: o.aproximado ? 0.35 : 0.8,
      }).bindPopup(() => balao(o));
      const n = posicao.get(o.cno);
      if (n) c.bindTooltip(String(n), { permanent: true, direction: 'center', className: 'numero-parada' });
      c.addTo(camada);
      pontos.push([o.lat, o.lon]);
    }
    const caminho: Leaflet.LatLngExpression[] = [];
    if (partida && rota.length) caminho.push([partida.lat, partida.lon]);
    for (const o of rota) if (o.lat != null && o.lon != null) caminho.push([o.lat, o.lon]);
    if (caminho.length > 1) L.polyline(caminho, { color: '#e0a526', weight: 3, opacity: 0.85 }).addTo(camada);
    if (partida) {
      L.circleMarker([partida.lat, partida.lon], { radius: 8, color: '#ffffff', weight: 3, fillColor: '#111827', fillOpacity: 1 })
        .bindTooltip(`Saída: ${seguro(partida.nome)}`)
        .addTo(camada);
      pontos.push([partida.lat, partida.lon]);
    }
    if (!enquadrado && pontos.length) {
      mapa.fitBounds(L.latLngBounds(pontos), { padding: [30, 30], maxZoom: 15 });
      enquadrado = true;
    }
  }

  /** Redesenha quando a lista, a seleção ou a rota mudam. */
  $effect(() => {
    void obras;
    void selecionadas;
    void rota;
    void partida;
    desenhar();
  });

  /** Mostra a obra no mapa (chamado pela tela). */
  export function mostrar(o: Obra) {
    if (mapa && o.lat != null && o.lon != null) mapa.setView([o.lat, o.lon], 17);
  }

  /** Enquadra a rota de novo (quando a rota muda). */
  export function enquadrar() {
    enquadrado = false;
    desenhar();
  }
</script>

<!-- `isolate`: as camadas do Leaflet (z-index 400 a 1000) ficam por baixo das abas do celular e da ficha -->
<div bind:this={caixa} class="isolate w-full rounded-[2px] border border-borda {escolherPonto ? 'cursor-crosshair' : ''}" style:height={altura} data-mapa-obras></div>

<style>
  :global(.numero-parada) {
    background: transparent;
    border: 0;
    box-shadow: none;
    color: #fff;
    font-weight: 700;
    font-size: 11px;
  }
</style>
