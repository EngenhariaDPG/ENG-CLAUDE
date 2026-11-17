import type { AtalhoCriar, Rota } from '$lib/roteador';
import Agenda from './telas/Agenda.svelte';
import Empresas from './telas/Empresas.svelte';
import EmpresaFicha from './telas/EmpresaFicha.svelte';
import Cadastros from './telas/Cadastros.svelte';

/** Rotas do módulo Base (empresas, agenda, cadastros). */
export const rotas: Rota[] = [
  // 2.42 (ADR 0049): a Agenda é aba do "Hoje" e os setores são aba das Campanhas (só servem a elas);
  // `secao` mantém aceso no menu o item do conjunto
  { padrao: '/agenda', tela: Agenda, secao: '', paleta: 'Agenda', aba: { grupo: '/', rotulo: 'Agenda', ordem: 2, tecla: '2' } },
  {
    padrao: '/empresas', tela: Empresas, menu: { grupo: 'clientes', rotulo: 'Empresas', icone: 'empresas', tecla: '3', ordem: 40 },
    aba: { grupo: '/empresas', rotulo: 'Lista', ordem: 1 },
  },
  { padrao: '/empresas/:id', tela: EmpresaFicha },
  { padrao: '/cadastros', tela: Cadastros, secao: 'campanhas', paleta: 'Setores das campanhas', aba: { grupo: '/campanhas', rotulo: 'Setores', ordem: 3 } },
];

/** Atalhos de criação na paleta. */
export const criar: AtalhoCriar[] = [
  { rotulo: 'Nova empresa', caminho: '/empresas?novo=1' },
];
