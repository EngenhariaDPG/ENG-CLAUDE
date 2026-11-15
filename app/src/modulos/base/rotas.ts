import type { AtalhoCriar, Rota } from '$lib/roteador';
import Agenda from './telas/Agenda.svelte';
import Empresas from './telas/Empresas.svelte';
import EmpresaFicha from './telas/EmpresaFicha.svelte';
import Cadastros from './telas/Cadastros.svelte';

/** Rotas do módulo Base (empresas, agenda, cadastros). */
export const rotas: Rota[] = [
  { padrao: '/agenda', tela: Agenda, menu: { grupo: 'hoje', rotulo: 'Agenda', icone: 'agenda', tecla: '2', ordem: 20 } },
  { padrao: '/empresas', tela: Empresas, menu: { grupo: 'clientes', rotulo: 'Empresas', icone: 'empresas', tecla: '3', ordem: 40 } },
  { padrao: '/empresas/:id', tela: EmpresaFicha },
  { padrao: '/cadastros', tela: Cadastros, menu: { grupo: 'cadastros', rotulo: 'Setores', icone: 'lista', ordem: 930 }, paleta: 'Cadastros' },
];

/** Atalhos de criação na paleta. */
export const criar: AtalhoCriar[] = [
  { rotulo: 'Nova empresa', caminho: '/empresas?novo=1' },
];
