// O GPS da obra (fase 15, F15-R03): o ponto onde o Denys está, o endereço desse ponto e o mapa.
//
// - O ponto: no aparelho, o plugin `geolocation` do Tauri (pede a permissão do Android na primeira vez); no
//   navegador (os testes), o `navigator.geolocation`.
// - O endereço: com internet, o serviço público do OpenStreetMap (Nominatim) diz a rua, o número, a cidade e a UF
//   do ponto. Sem internet, ou se o serviço falhar, volta vazio e a tela avisa que o endereço fica para depois.
// - O mapa: o Google Maps no ponto (no Android, abre o aplicativo de mapas).

import { noAparelho } from './nativo';

/** Um ponto do GPS, em graus. */
export interface Ponto {
  latitude: number;
  longitude: number;
}

/** O endereço que o serviço de mapas achou para o ponto. */
export interface EnderecoDoPonto {
  endereco: string | null;
  cidade: string | null;
  uf: string | null;
}

/** O prazo do GPS e do endereço (ms): no canteiro, o sinal pode demorar. */
const PRAZO = 20000;

/** Lê o ponto onde o celular está. Erra com uma frase para a tela (sem permissão, sem sinal). */
export async function lerPonto(): Promise<Ponto> {
  if (noAparelho) {
    const g = await import('@tauri-apps/plugin-geolocation');
    let p = await g.checkPermissions();
    if (p.location !== 'granted') p = await g.requestPermissions(['location']);
    if (p.location !== 'granted') throw new Error('Sem permissão para o GPS: libere a localização do Eng Campo nos ajustes do Android');
    const pos = await g.getCurrentPosition({ enableHighAccuracy: true, timeout: PRAZO, maximumAge: 0 });
    return { latitude: pos.coords.latitude, longitude: pos.coords.longitude };
  }
  return new Promise((ok, falha) => {
    if (!navigator.geolocation) return falha(new Error('Este aparelho não tem GPS'));
    navigator.geolocation.getCurrentPosition(
      (pos) => ok({ latitude: pos.coords.latitude, longitude: pos.coords.longitude }),
      (e) => falha(new Error(e.code === 1 ? 'Sem permissão para o GPS' : 'O GPS não respondeu: tente perto de uma janela ou ao ar livre')),
      { enableHighAccuracy: true, timeout: PRAZO, maximumAge: 0 },
    );
  });
}

/** O ponto arredondado em 6 casas (cerca de 10 cm), como fica gravado. */
export const arredondar = (n: number) => Math.round(n * 1e6) / 1e6;

/** A resposta do Nominatim que interessa (o endereço por partes). */
interface RespostaNominatim {
  address?: Record<string, string | undefined>;
}

/** A UF pelo código ISO do estado ("BR-MG" → "MG"); fora do Brasil, vazio. */
function ufDe(a: Record<string, string | undefined>): string | null {
  const iso = a['ISO3166-2-lvl4'];
  return iso?.startsWith('BR-') ? iso.slice(3) : null;
}

/** O endereço do ponto pela internet (Nominatim, do OpenStreetMap); sem internet ou sem resposta, `null`. */
export async function enderecoDoPonto(p: Ponto): Promise<EnderecoDoPonto | null> {
  const url = `https://nominatim.openstreetmap.org/reverse?format=jsonv2&addressdetails=1&accept-language=pt-BR&lat=${p.latitude}&lon=${p.longitude}`;
  const prazo = new AbortController();
  const relogio = setTimeout(() => prazo.abort(), PRAZO);
  try {
    const r = await fetch(url, { signal: prazo.signal, headers: { accept: 'application/json' } });
    if (!r.ok) return null;
    const a = ((await r.json()) as RespostaNominatim).address ?? {};
    const rua = a.road ?? a.pedestrian ?? a.footway ?? null;
    const numero = a.house_number ?? null;
    const bairro = a.suburb ?? a.neighbourhood ?? null;
    const endereco = rua ? [numero ? `${rua}, ${numero}` : rua, bairro].filter(Boolean).join(' – ') : bairro;
    return { endereco, cidade: a.city ?? a.town ?? a.village ?? a.municipality ?? null, uf: ufDe(a) };
  } catch {
    return null;
  } finally {
    clearTimeout(relogio);
  }
}

/** O endereço do mapa no ponto. */
export const linkDoMapa = (p: Ponto) => `https://www.google.com/maps/search/?api=1&query=${p.latitude},${p.longitude}`;

/** Abre o ponto no aplicativo de mapas (no navegador, numa aba nova). */
export async function abrirMapa(p: Ponto): Promise<void> {
  if (noAparelho) {
    const { openUrl } = await import('@tauri-apps/plugin-opener');
    return openUrl(linkDoMapa(p));
  }
  window.open(linkDoMapa(p), '_blank', 'noopener');
}
