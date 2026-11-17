import type { Rota } from '$lib/roteador';
import Painel from './telas/Painel.svelte';

/** Rotas do módulo Painel (a primeira tela do Eng). */
export const rotas: Rota[] = [
  // 2.42: o item "Hoje" do menu; a Agenda é a aba ao lado (modulos/base/rotas.ts)
  {
    padrao: '/', tela: Painel, menu: { grupo: 'hoje', rotulo: 'Hoje', icone: 'painel', tecla: '1', ordem: 10 },
    paleta: 'Hoje (painel do dia)', aba: { grupo: '/', rotulo: 'Hoje', ordem: 1 },
  },
];
