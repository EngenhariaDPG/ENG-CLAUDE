import type { Rota } from '$lib/roteador';
import Painel from './telas/Painel.svelte';

/** Rotas do módulo Painel (a primeira tela do Eng). */
export const rotas: Rota[] = [
  { padrao: '/', tela: Painel, menu: { grupo: 'hoje', rotulo: 'Painel', icone: 'painel', tecla: '1', ordem: 10 }, paleta: 'Painel do dia' },
];
