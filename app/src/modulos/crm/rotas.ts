import type { AtalhoCriar, Rota } from '$lib/roteador';
import Funil from './telas/Funil.svelte';
import OportunidadeVer from './telas/OportunidadeVer.svelte';
import Propostas from './telas/Propostas.svelte';
import PropostaVer from './telas/PropostaVer.svelte';
import Catalogo from './telas/Catalogo.svelte';
import Exigencias from './telas/Exigencias.svelte';
import Carteira from './telas/Carteira.svelte';
import Entradas from './telas/Entradas.svelte';
import Parceiros from './telas/Parceiros.svelte';

/** Rotas do módulo CRM (funil, propostas, carteira, catálogo). */
export const rotas: Rota[] = [
  { padrao: '/funil', tela: Funil, menu: { grupo: 'vender', rotulo: 'Funil', icone: 'funil', tecla: '4', ordem: 50 } },
  { padrao: '/entradas', tela: Entradas, menu: { grupo: 'clientes', rotulo: 'Entradas', icone: 'telefone', tecla: '7', ordem: 45 }, paleta: 'Contatos que chegaram (site, WhatsApp, telefone)' },
  { padrao: '/oportunidades/:id', tela: OportunidadeVer, secao: 'funil' },
  { padrao: '/propostas', tela: Propostas, menu: { grupo: 'vender', rotulo: 'Propostas', icone: 'propostas', tecla: '5', ordem: 70 } },
  { padrao: '/propostas/:id', tela: PropostaVer },
  { padrao: '/carteira', tela: Carteira, menu: { grupo: 'vender', rotulo: 'Carteira', icone: 'contrato', tecla: '6', ordem: 80 }, paleta: 'Carteira de clientes (vencimentos e renovações)' },
  { padrao: '/parceiros', tela: Parceiros, menu: { grupo: 'clientes', rotulo: 'Parceiros', icone: 'lista', ordem: 85 }, paleta: 'Parceiros que indicam clientes' },
  { padrao: '/config/servicos', tela: Catalogo, secao: 'config/servicos', menu: { grupo: 'cadastros', rotulo: 'Catálogo de serviços', icone: 'catalogo', ordem: 910 }, paleta: 'Catálogo de serviços' },
  { padrao: '/config/obrigacoes', tela: Exigencias, secao: 'config/obrigacoes', menu: { grupo: 'cadastros', rotulo: 'Obrigações', icone: 'lista', ordem: 920 }, paleta: 'Tabela de obrigações' },
];

/** Atalhos de criação na paleta. */
export const criar: AtalhoCriar[] = [
  { rotulo: 'Nova oportunidade', caminho: '/funil?novo=1' },
  { rotulo: 'Registrar contato que chegou', caminho: '/entradas?novo=1' },
  { rotulo: 'Novo parceiro', caminho: '/parceiros?novo=1' },
  { rotulo: 'Novo serviço no catálogo', caminho: '/config/servicos?novo=1' },
  { rotulo: 'Nova regra na tabela de obrigações', caminho: '/config/obrigacoes?novo=1' },
];
