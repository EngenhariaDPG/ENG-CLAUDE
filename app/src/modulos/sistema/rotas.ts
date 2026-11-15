import type { Rota } from '$lib/roteador';
import Configuracoes from './telas/Configuracoes.svelte';

/** Rotas do módulo Sistema (configurações). */
export const rotas: Rota[] = [
  {
    padrao: '/config',
    tela: Configuracoes,
    menu: { grupo: 'cadastros', rotulo: 'Configurações', icone: 'config', ordem: 990 },
    paleta: 'Configurações',
    props: (_p, ctx) => ({ status: ctx?.status, onalterado: ctx?.recarregarStatus }),
  },
];
