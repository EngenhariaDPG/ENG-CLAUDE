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
import ObrasCno from './telas/ObrasCno.svelte';
import SetoresCidade from './telas/SetoresCidade.svelte';
import BaseReceita from './telas/BaseReceita.svelte';
import Personas from './telas/Personas.svelte';

/** Rotas do módulo Prospecção (campanhas, leads, e-mail, vendas, Raio-X). */
export const rotas: Rota[] = [
  // 2.42 (ADR 0049): Campanhas abre o grupo Prospectar e leva Personas e Setores como abas (só servem
  // às campanhas); o E-mail veio de Clientes (é a fila das campanhas); o Mapa virou a aba de Empresas.
  {
    padrao: '/campanhas', tela: Campanhas, menu: { grupo: 'prospectar', rotulo: 'Campanhas', icone: 'campanha', tecla: '9', ordem: 52 },
    aba: { grupo: '/campanhas', rotulo: 'Campanhas', ordem: 1 },
  },
  { padrao: '/campanhas/nova', tela: CampanhaNova },
  { padrao: '/personas', tela: Personas, secao: 'campanhas', paleta: 'Personas (para quem as campanhas falam)', aba: { grupo: '/campanhas', rotulo: 'Personas', ordem: 2 } },
  { padrao: '/campanhas/:id', tela: CampanhaVer },
  { padrao: '/leads/:id', tela: LeadVer, secao: 'campanhas' },
  { padrao: '/licitacoes', tela: Licitacoes, menu: { grupo: 'prospectar', rotulo: 'Licitações', icone: 'propostas', tecla: '8', ordem: 65 }, paleta: 'Editais abertos no PNCP' },
  // fase 9 (F9-R04): as obras novas do Cadastro Nacional de Obras, junto das Licitações
  { padrao: '/obras-cno', tela: ObrasCno, menu: { grupo: 'prospectar', rotulo: 'Obras do CNO', icone: 'obra', ordem: 65.5 }, paleta: 'Obras novas no Cadastro Nacional de Obras (CNO)' },
  // fase 24 (F24-R06): os setores da cidade com mais empregados e mais acidentes (RAIS, Caged e CAT)
  { padrao: '/setores-cidade', tela: SetoresCidade, menu: { grupo: 'prospectar', rotulo: 'Setores da cidade', icone: 'alerta', ordem: 65.7 }, paleta: 'Setores da cidade com mais empregados e mais acidentes de trabalho' },
  // fase 25 (F25-R03): a lista da base da Receita com os filtros da campanha
  { padrao: '/base-receita', tela: BaseReceita, menu: { grupo: 'prospectar', rotulo: 'Base da Receita', icone: 'base', ordem: 65.8 }, paleta: 'Base da Receita: lista e exportação das empresas com os filtros da campanha' },
  { padrao: '/radar', tela: Radar, menu: { grupo: 'prospectar', rotulo: 'Raio-X de negócios', icone: 'raio', ordem: 66 } },
  { padrao: '/email', tela: Email, menu: { grupo: 'prospectar', rotulo: 'E-mail', icone: 'email', ordem: 170 } },
  // "Resultados" (o antigo Gestão → Vendas): meta, revisão da semana, mercado e motivos de compra
  { padrao: '/vendas', tela: Vendas, menu: { grupo: 'resultados', rotulo: 'Resultados', icone: 'vendas', tecla: '0', ordem: 160 }, paleta: 'Resultados de vendas (meta e revisão da semana)' },
  { padrao: '/vendas/hipoteses/:id', tela: HipoteseVer },
  {
    padrao: '/mapa', tela: MapaClientes, secao: 'empresas', paleta: 'Mapa dos clientes (e os contatos de uma campanha)',
    aba: { grupo: '/empresas', rotulo: 'Mapa', ordem: 2 },
  },
];
