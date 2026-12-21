// As rotas e o menu do Eng ERP. Tela nova: uma linha aqui (o menu do topo, a seção acesa e as teclas
// Alt+número saem desta tabela, como no Comercial).

import CriarPelaRota from './telas/CriarPelaRota.svelte';
import type { RotaBase } from '$lib/roteador';
import { ICONE_DO_CAMINHO } from '$lib/ui/iconesApp';
import Hoje from './telas/Hoje.svelte';
import Configuracoes from './telas/Configuracoes.svelte';
import Parceiros from './telas/Parceiros.svelte';
import ClienteDoCrm from './telas/cliente/ClienteDoCrm.svelte';
import Parceiro from './telas/Parceiro.svelte';
import Servico from './telas/Servico.svelte';
import Orcamentos from './telas/Orcamentos.svelte';
import Orcamento from './telas/Orcamento.svelte';
import Contratos from './telas/Contratos.svelte';
import Contrato from './telas/Contrato.svelte';
import OrdensServico from './telas/OrdensServico.svelte';
import OrdemServico from './telas/OrdemServico.svelte';
import Financeiro from './telas/Financeiro.svelte';
import Ajuda from './telas/Ajuda.svelte';
import Documentos from './telas/Documentos.svelte';
import Documento from './telas/Documento.svelte';
import Projetos from './telas/Projetos.svelte';
import MapaClientes from './telas/MapaClientes.svelte';
import Projeto from './telas/Projeto.svelte';
import MapaProjetos from './telas/MapaProjetos.svelte';
import Equipamentos from './telas/Equipamentos.svelte';
import Equipamento from './telas/Equipamento.svelte';
import InspecaoDoEquipamento from './telas/InspecaoDoEquipamento.svelte';
import CalendarioInspecoes from './telas/CalendarioInspecoes.svelte';
import Vistorias from './telas/Vistorias.svelte';
import Obras from './telas/Obras.svelte';
import VindosDoCelular from './telas/VindosDoCelular.svelte';
import Obra from './telas/Obra.svelte';
import ModelosChecklist from './telas/ModelosChecklist.svelte';
import ModeloChecklist from './telas/ModeloChecklist.svelte';
import LaudoDaInspecao from './telas/LaudoDaInspecao.svelte';

/**
 * Os grupos do menu do topo do ERP, na ordem. 1.4 (ADR 0049, o "banho de loja"): o menu segue o
 * trabalho — Hoje, Projetos, Clientes, Orçamentos e contratos, Ordens de serviço, Documentos e
 * Financeiro. "Cadastros" e "Sistema" saíram: o que se ajusta uma vez foi para a engrenagem
 * (Configurações), e o mapa virou a aba Mapa de Clientes e de Projetos.
 */
export const GRUPOS = [
  ['hoje', 'Hoje'],
  ['projetos', 'Projetos'],
  ['clientes', 'Clientes'],
  ['vender', 'Orçamentos e contratos'],
  ['executar', 'Ordens de serviço'],
  // fase 8: os equipamentos das locadoras nas obras e as inspeções
  ['equipamentos', 'Equipamentos'],
  ['documentos', 'Documentos'],
  ['financeiro', 'Financeiro'],
] as const;

/** Um grupo do menu do ERP. */
export type GrupoErp = (typeof GRUPOS)[number][0];

/** Uma rota do ERP, com o item do menu dele. */
export interface RotaErp extends RotaBase {
  menu?: { grupo: GrupoErp; rotulo: string; icone: string; tecla?: string; ordem: number };
  /** tecla Alt+número de uma tela fora do menu (as das Configurações guardaram as delas) */
  tecla?: string;
}

/** As páginas das Configurações com caminho próprio (a engrenagem acende nelas). */
const config = (pagina?: string, tecla?: string): Omit<RotaErp, 'padrao'> => ({
  tela: Configuracoes, secao: 'config', props: () => (pagina ? { pagina } : {}), tecla,
});

/** Todas as rotas do ERP. */
export const ROTAS: RotaErp[] = [
  { padrao: '/', tela: Hoje, menu: { grupo: 'hoje', rotulo: 'Hoje', icone: 'inicio', tecla: '1', ordem: 10 } },
  {
    padrao: '/projetos', tela: Projetos, menu: { grupo: 'projetos', rotulo: 'Projetos', icone: 'projeto', ordem: 50 },
    aba: { grupo: '/projetos', rotulo: 'Lista', ordem: 1 },
  },
  { padrao: '/projetos/mapa', tela: MapaProjetos, secao: 'projetos', aba: { grupo: '/projetos', rotulo: 'Mapa', ordem: 2 } },
  { padrao: '/projetos/novo', tela: CriarPelaRota, props: () => ({ tipo: 'projeto' }) },
  { padrao: '/projetos/:id', tela: Projeto },
  {
    padrao: '/clientes', tela: Parceiros, menu: { grupo: 'clientes', rotulo: 'Clientes e fornecedores', icone: 'clientes', tecla: '2', ordem: 60 },
    aba: { grupo: '/clientes', rotulo: 'Lista', ordem: 1 },
  },
  { padrao: '/mapa', tela: MapaClientes, secao: 'clientes', aba: { grupo: '/clientes', rotulo: 'Mapa', ordem: 2 } },
  // F6-R04: os endereços de criar abrem a janela curta sobre a lista (telas/CriarPelaRota.svelte)
  { padrao: '/clientes/novo', tela: CriarPelaRota, props: () => ({ tipo: 'cliente' }) },
  // 1.6 (F5-R07): o "Abrir no Eng ERP" do Eng CRM chega pelo id de lá
  { padrao: '/clientes/do-crm/:id', tela: ClienteDoCrm, props: (p) => ({ idEng: Number(p.id) }) },
  { padrao: '/clientes/:id', tela: Parceiro },
  { padrao: '/orcamentos', tela: Orcamentos, menu: { grupo: 'vender', rotulo: 'Orçamentos', icone: 'orcamento', tecla: '4', ordem: 100 } },
  { padrao: '/orcamentos/novo', tela: CriarPelaRota, props: () => ({ tipo: 'orcamento' }) },
  { padrao: '/orcamentos/novo/projeto/:projeto', tela: CriarPelaRota, props: (p) => ({ tipo: 'orcamento', projeto: Number(p.projeto) }) },
  { padrao: '/orcamentos/:id', tela: Orcamento },
  { padrao: '/contratos', tela: Contratos, menu: { grupo: 'vender', rotulo: 'Contratos', icone: 'contrato', tecla: '5', ordem: 110 } },
  { padrao: '/contratos/novo', tela: CriarPelaRota, props: () => ({ tipo: 'contrato' }) },
  { padrao: '/contratos/do-orcamento/:orcamento', tela: Contrato, props: (p) => ({ orcamento: Number(p.orcamento) }) },
  { padrao: '/contratos/:id', tela: Contrato },
  { padrao: '/os', tela: OrdensServico, menu: { grupo: 'executar', rotulo: 'Ordens de serviço', icone: 'os', tecla: '6', ordem: 150 } },
  { padrao: '/os/nova', tela: CriarPelaRota, props: () => ({ tipo: 'os' }) },
  { padrao: '/os/nova/projeto/:projeto', tela: CriarPelaRota, props: (p) => ({ tipo: 'os', projeto: Number(p.projeto) }) },
  { padrao: '/os/do-contrato/:contrato', tela: OrdemServico, props: (p) => ({ contrato: Number(p.contrato) }) },
  { padrao: '/os/do-orcamento/:orcamento', tela: OrdemServico, props: (p) => ({ orcamento: Number(p.orcamento) }) },
  { padrao: '/os/:id', tela: OrdemServico },
  // fase 8 do acabamento: equipamentos em obra, o calendário das inspeções, as obras e a tela da inspeção
  {
    padrao: '/equipamentos', tela: Equipamentos, menu: { grupo: 'equipamentos', rotulo: 'Equipamentos', icone: 'equipamento', ordem: 155 },
    aba: { grupo: '/equipamentos', rotulo: 'Lista', ordem: 1 },
  },
  { padrao: '/equipamentos/calendario', tela: CalendarioInspecoes, secao: 'equipamentos', aba: { grupo: '/equipamentos', rotulo: 'Calendário', ordem: 2 } },
  // fase 31 (F31-R01): as vistorias do período, agrupadas, e o relatório do período
  { padrao: '/equipamentos/vistorias', tela: Vistorias, secao: 'equipamentos', aba: { grupo: '/equipamentos', rotulo: 'Vistorias', ordem: 2.5 } },
  { padrao: '/obras', tela: Obras, secao: 'equipamentos', aba: { grupo: '/equipamentos', rotulo: 'Obras', ordem: 3 } },
  // F8-R13: a importação do que o Eng Campo criou ou mudou na rua
  { padrao: '/equipamentos/do-celular', tela: VindosDoCelular, secao: 'equipamentos', aba: { grupo: '/equipamentos', rotulo: 'Vindos do celular', ordem: 4 } },
  // fase 11 (F11-R02): os modelos de checklist com o relatório montado com blocos
  { padrao: '/equipamentos/modelos', tela: ModelosChecklist, secao: 'equipamentos', aba: { grupo: '/equipamentos', rotulo: 'Modelos de checklist', ordem: 5 } },
  { padrao: '/equipamentos/modelos/novo', tela: ModeloChecklist, secao: 'equipamentos', props: () => ({}) },
  { padrao: '/equipamentos/modelos/:id', tela: ModeloChecklist, secao: 'equipamentos', props: (p) => ({ id: Number(p.id) }) },
  // fase 12 (F12-R01): o laudo técnico de uma inspeção
  { padrao: '/equipamentos/inspecoes/:id/laudo', tela: LaudoDaInspecao, secao: 'equipamentos', props: (p) => ({ inspecao: Number(p.id) }) },
  { padrao: '/obras/novo', tela: CriarPelaRota, props: () => ({ tipo: 'obra' }) },
  { padrao: '/obras/:id', tela: Obra, secao: 'equipamentos' },
  { padrao: '/equipamentos/novo', tela: CriarPelaRota, props: () => ({ tipo: 'equipamento' }) },
  { padrao: '/equipamentos/:id/inspecao', tela: InspecaoDoEquipamento, secao: 'equipamentos', props: (p) => ({ id: Number(p.id) }) },
  { padrao: '/equipamentos/:id', tela: Equipamento },
  { padrao: '/documentos', tela: Documentos, menu: { grupo: 'documentos', rotulo: 'Documentos', icone: 'documentos', tecla: '0', ordem: 160 } },
  { padrao: '/documentos/:id', tela: Documento },
  { padrao: '/financeiro', tela: Financeiro, menu: { grupo: 'financeiro', rotulo: 'Financeiro', icone: 'financeiro', tecla: '7', ordem: 170 } },
  // a engrenagem: Configurações com as páginas que tinham menu próprio (mesmos caminhos e teclas)
  { padrao: '/config', ...config(undefined, '9') },
  { padrao: '/empresa', ...config('empresa', '8') },
  { padrao: '/catalogo', ...config('catalogo', '3') },
  { padrao: '/custo-hora', ...config('custo-hora') },
  { padrao: '/crm', ...config('crm') },
  { padrao: '/catalogo/novo', tela: Servico, secao: 'config' },
  { padrao: '/catalogo/:id', tela: Servico, secao: 'config' },
  { padrao: '/ajuda', tela: Ajuda, secao: 'config' },
];

/** O menu do topo: os grupos na ordem, cada um com as suas telas (grupo vazio sai). */
export function menuPorGrupo() {
  const itens = ROTAS.filter((r) => r.menu)
    .map((r) => ({ ...r.menu!, caminho: r.padrao }))
    .sort((a, b) => a.ordem - b.ordem);
  return GRUPOS.map(([id, rotulo]) => ({ id, rotulo, itens: itens.filter((i) => i.grupo === id) })).filter((g) => g.itens.length);
}

/**
 * As áreas do botão Áreas do topo (fase 21, F21-R02): o menu e, depois de cada tela, as abas dela que têm ícone
 * próprio (Obras, Vindos do celular e Modelos de checklist, em Equipamentos). Assim o painel tem os mesmos blocos da
 * tela Hoje. Abas sem ícone próprio (o Calendário) ficam só nas abas da tela.
 */
export function areasPorGrupo() {
  return menuPorGrupo().map((g) => ({
    ...g,
    itens: g.itens.flatMap((i) => [
      i,
      ...ROTAS.filter((r) => r.aba?.grupo === i.caminho && r.padrao !== i.caminho && ICONE_DO_CAMINHO[r.padrao])
        .sort((a, b) => a.aba!.ordem - b.aba!.ordem)
        .map((r) => ({ caminho: r.padrao, rotulo: r.aba!.rotulo, icone: i.icone, tecla: r.tecla })),
    ]),
  }));
}
