import MapaClientes from './telas/MapaClientes.svelte';
import type { Rota } from '$lib/roteador';
import Radar from './telas/Radar.svelte';
import Campanhas from './telas/Campanhas.svelte';
import CampanhaNova from './telas/CampanhaNova.svelte';
import CampanhaVer from './telas/CampanhaVer.svelte';
import LeadVer from './telas/LeadVer.svelte';
import Vendas from './telas/Vendas.svelte';
import HipoteseVer from './telas/HipoteseVer.svelte';
import Email from './telas/Email.svelte';
import Licitacoes from './telas/Licitacoes.svelte';
import Personas from './telas/Personas.svelte';

/** Rotas do módulo Prospecção (campanhas, leads, e-mail, vendas, Raio-X). */
export const rotas: Rota[] = [
  { padrao: '/radar', tela: Radar, menu: { grupo: 'prospectar', rotulo: 'Raio-X de negócios', icone: 'raio', ordem: 60 } },
  { padrao: '/licitacoes', tela: Licitacoes, menu: { grupo: 'prospectar', rotulo: 'Licitações', icone: 'propostas', tecla: '8', ordem: 65 }, paleta: 'Editais abertos no PNCP' },
  { padrao: '/campanhas', tela: Campanhas, menu: { grupo: 'prospectar', rotulo: 'Campanhas', icone: 'campanha', tecla: '9', ordem: 150 } },
  { padrao: '/campanhas/nova', tela: CampanhaNova },
  { padrao: '/personas', tela: Personas, menu: { grupo: 'prospectar', rotulo: 'Personas', icone: 'atividade', ordem: 155 }, paleta: 'Para quem as campanhas falam' },
  { padrao: '/campanhas/:id', tela: CampanhaVer },
  { padrao: '/leads/:id', tela: LeadVer, secao: 'campanhas' },
  { padrao: '/vendas', tela: Vendas, menu: { grupo: 'gestao', rotulo: 'Vendas', icone: 'vendas', tecla: '0', ordem: 160 } },
  { padrao: '/vendas/hipoteses/:id', tela: HipoteseVer },
  { padrao: '/mapa', tela: MapaClientes, menu: { grupo: 'clientes', rotulo: 'Mapa dos clientes', icone: 'mapa', ordem: 45 }, paleta: 'Onde fica cada cliente (e os contatos de uma campanha)' },
  { padrao: '/email', tela: Email, menu: { grupo: 'clientes', rotulo: 'E-mail', icone: 'email', ordem: 170 } },
];
