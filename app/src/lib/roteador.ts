// Roteador por tabela (etapa 6 da ADR 0022): cada módulo declara as suas rotas em
// `modulos/<módulo>/rotas.ts` e o App só procura a rota do caminho aqui. O menu do topo (por
// grupos, 2.34), as teclas Alt+número, a seção acesa e os atalhos da paleta saem da mesma tabela.

import type { Component } from 'svelte';
import type { StatusSistema } from './tipos';

/** O que o App entrega às telas que precisam dele (hoje só as Configurações). */
export interface ContextoDaTela {
  status: StatusSistema;
  /** pede o status do servidor de novo (depois de mudar a configuração) */
  recarregarStatus: () => void;
}

/**
 * Os grupos do menu do topo, na ordem (2.34: a barra superior no lugar do menu lateral).
 * 2.42 (ADR 0049, o "banho de loja"): os grupos seguem o uso — Hoje, Vender, Clientes, Prospectar e
 * Resultados. "Cadastros" saiu: o que era configuração foi para a engrenagem (Configurações) e o que
 * servia a outra tela virou aba dela (ver `AbaDeSecao`).
 */
export const GRUPOS_MENU = [
  ['hoje', 'Hoje'],
  ['vender', 'Vender'],
  ['clientes', 'Clientes'],
  ['prospectar', 'Prospectar'],
  ['resultados', 'Resultados'],
] as const;

/** Um grupo do menu do topo. */
export type GrupoMenu = (typeof GRUPOS_MENU)[number][0];

/** Item do menu do topo (só nas rotas de lista de cada seção). */
export interface ItemDeMenu {
  rotulo: string;
  icone: string;
  /** grupo do menu do topo */
  grupo: GrupoMenu;
  /** tecla do atalho Alt+número */
  tecla?: string;
  /** posição no menu (menor primeiro) */
  ordem: number;
}

/**
 * Uma tela que é aba de outra (2.42): as telas com o mesmo `grupo` aparecem como abas no alto umas das
 * outras (Campanhas · Personas · Setores, Lista · Mapa). Cada uma continua com o seu caminho, então os
 * links e a paleta seguem valendo; só a navegação entre elas fica junta.
 */
export interface AbaDeSecao {
  /** caminho da tela principal do conjunto (a que está no menu), ex.: `/campanhas` */
  grupo: string;
  /** rótulo da aba */
  rotulo: string;
  /** posição entre as abas (menor primeiro) */
  ordem: number;
  /** tecla do atalho Alt+número, para a aba que não está no menu (a Agenda) */
  tecla?: string;
}

/** Atalho de criação na paleta (Ctrl+K). */
export interface AtalhoCriar {
  rotulo: string;
  caminho: string;
}

/** O que toda rota tem, em qualquer produto (o Eng ERP usa o mesmo roteador com o seu menu). */
export interface RotaBase {
  /**
   * Padrão do caminho: `/empresas`, `/empresas/:id`, `/campanhas/nova`, `/os/:id/relatorio`; `/` é o
   * painel. Casa pelo começo do caminho (trechos a mais são da própria tela, como antes).
   */
  padrao: string;
  /** a tela */
  tela: Component<any>;
  /** props da tela a partir dos parâmetros; sem isto, `:id` vira número */
  props?: (p: Record<string, string>, ctx?: ContextoDaTela) => Record<string, unknown>;
  /** seção do menu que fica acesa (sem isto, o primeiro trecho do padrão) */
  secao?: string;
  /** rótulo na paleta "Ir para" (rotas sem menu; as com menu usam o rótulo do menu) */
  paleta?: string;
  /** esta tela é uma aba de um conjunto de telas irmãs (2.42) */
  aba?: AbaDeSecao;
}

/** Uma rota do Eng Comercial (com o item do menu do topo dele). */
export interface Rota extends RotaBase {
  /** item do menu do topo */
  menu?: ItemDeMenu;
}

/** A rota do caminho, com as props da tela. */
export interface Casamento<R extends RotaBase = Rota> {
  rota: R & { secao: string };
  props: Record<string, unknown>;
}

function trechos(caminho: string): string[] {
  return caminho.split('?')[0].split('/').filter(Boolean);
}

/** Acha a rota do caminho: casa pelo começo, ganha a mais longa e, no empate, a com mais trechos fixos. */
export function casar<R extends RotaBase>(rotas: R[], caminho: string, ctx?: ContextoDaTela): Casamento<R> | null {
  const partes = trechos(caminho);
  let melhor: { rota: R; params: Record<string, string>; nota: number } | null = null;
  for (const rota of rotas) {
    const p = trechos(rota.padrao);
    if (p.length === 0 ? partes.length !== 0 : partes.length < p.length) continue;
    const params: Record<string, string> = {};
    let fixos = 0;
    let ok = true;
    for (let i = 0; i < p.length; i++) {
      if (p[i].startsWith(':')) params[p[i].slice(1)] = decodeURIComponent(partes[i]);
      else if (p[i] === partes[i]) fixos++;
      else {
        ok = false;
        break;
      }
    }
    const nota = p.length * 100 + fixos;
    if (ok && (!melhor || nota > melhor.nota)) melhor = { rota, params, nota };
  }
  if (!melhor) return null;
  const { rota, params } = melhor;
  const props = rota.props ? rota.props(params, ctx) : 'id' in params ? { id: Number(params.id) } : {};
  return { rota: { ...rota, secao: rota.secao ?? trechos(rota.padrao)[0] ?? '' }, props };
}

/** Uma aba de um conjunto de telas irmãs, já com o caminho. */
export type AbaComCaminho = AbaDeSecao & { caminho: string };

/**
 * As abas do conjunto `grupo` (2.42): as telas irmãs na ordem, ex.: `/campanhas` → Campanhas, Personas,
 * Setores. Serve às duas tabelas de rotas (Eng CRM e Eng ERP).
 */
export function abasDoConjunto<R extends RotaBase>(grupo: string, rotas: R[]): AbaComCaminho[] {
  return rotas
    .filter((r) => r.aba?.grupo === grupo)
    .map((r) => ({ ...(r.aba as AbaDeSecao), caminho: r.padrao }))
    .sort((a, b) => a.ordem - b.ordem);
}
