// As contas da ficha do lugar da obra (fase 22), separadas da tela para o teste conferir sem navegador:
// os links para o Google, o texto da data da foto (F22-R02) e o pedaço da imagem que mostra o ponto (a miniatura de
// cada foto antiga, F22-R04).
import type { CamadaSatelite, FotoSatelite } from '../../gerado/api';
import { data as dataBr } from '$lib/formato';

/** Os botões que abrem o lugar fora do ERP (F22-R01): nome e endereço. */
export function linksExternos(lat: number, lon: number): { nome: string; url: string }[] {
  const p = `${lat},${lon}`;
  return [
    { nome: 'Google Maps', url: `https://www.google.com/maps/search/?api=1&query=${p}` },
    { nome: 'Street View', url: `https://www.google.com/maps/@?api=1&map_action=pano&viewpoint=${p}` },
    // a câmera a 800 m do chão, inclinada 35°: dá para ver o prédio em 3D
    { nome: 'Google Earth', url: `https://earth.google.com/web/@${p},700a,800d,35y,0h,35t,0r` },
  ];
}

/** "34 cm por pixel" (até 1 m em centímetros, acima em metros). */
export function resolucao(m: number | null | undefined): string {
  if (m == null) return '';
  return m < 1 ? `${Math.round(m * 100)} cm por pixel` : `${m.toLocaleString('pt-BR', { maximumFractionDigits: 1 })} m por pixel`;
}

/** O que se sabe da foto, numa linha: a data, a resolução e de quem é. */
export function detalheDaFoto(f: FotoSatelite): string {
  const partes = [f.data ? `Foto de ${dataBr(f.data)}` : 'Foto sem data informada', resolucao(f.resolucao_m)];
  const quem = [f.origem, f.produto].filter(Boolean).join(', ');
  if (quem) partes.push(quem);
  return partes.filter(Boolean).join(' · ');
}

/**
 * A linha da data da foto embaixo do satélite (F22-R02). O Esri dá a data no ponto (vem do lugar consultado); o
 * Google, o ano (vem na camada); o Mapbox não informa. Na foto antiga, a data dela.
 */
export function textoDaData(camada: CamadaSatelite | null, foto: FotoSatelite | null | undefined, antiga: FotoSatelite | null): string {
  if (antiga) return `Foto antiga · ${detalheDaFoto(antiga)} · Esri Wayback`;
  if (!camada) return '';
  if (camada.data_texto) return camada.data_texto;
  if (camada.fornecedor === 'esri') return foto ? `${detalheDaFoto(foto)} · Esri` : 'Clique em "Atualizar dados" para ler a data da foto';
  return 'O fornecedor não informa a data da foto';
}

/** O pedaço (x, y) do mapa que tem o ponto, no zoom `z` (a conta padrão dos mapas na web). */
export function pedacoDoPonto(lat: number, lon: number, z: number): { x: number; y: number } {
  const n = 2 ** z;
  const r = (lat * Math.PI) / 180;
  return {
    x: Math.floor(((lon + 180) / 360) * n),
    y: Math.floor(((1 - Math.log(Math.tan(r) + 1 / Math.cos(r)) / Math.PI) / 2) * n),
  };
}

/** O endereço de um pedaço, a partir do modelo da camada (`{z}`, `{x}`, `{y}`). */
export function urlDoPedaco(modelo: string, z: number, x: number, y: number): string {
  return modelo.replace('{z}', String(z)).replace('{x}', String(x)).replace('{y}', String(y));
}

/** O endereço das versões antigas do Esri (o mesmo do servidor; a miniatura não precisa pedir a camada). */
export const ESRI_ANTIGA =
  'https://wayback.maptiles.arcgis.com/arcgis/rest/services/World_Imagery/WMTS/1.0.0/default028mm/MapServer/tile/{versao}/{z}/{y}/{x}';

/** A miniatura de uma foto antiga: o pedaço do zoom 17 (uns 300 m) que tem o ponto. */
export function miniatura(versao: number, lat: number, lon: number): string {
  const { x, y } = pedacoDoPonto(lat, lon, 17);
  return urlDoPedaco(ESRI_ANTIGA.replace('{versao}', String(versao)), 17, x, y);
}

/** O tipo do prédio no OpenStreetMap, em português (o mesmo de `eng_fontes::predio::tipo_em_portugues`). */
export function tipoPredio(t: string): string {
  const tipos: Record<string, string> = {
    residential: 'residencial', apartments: 'residencial', house: 'residencial',
    commercial: 'comercial', retail: 'comercial', office: 'comercial',
    industrial: 'industrial', warehouse: 'industrial', factory: 'industrial',
    hospital: 'hospital', school: 'escola', university: 'escola', college: 'escola',
    church: 'igreja', hotel: 'hotel', construction: 'em construção',
  };
  return tipos[t] ?? 'sem tipo no mapa';
}
