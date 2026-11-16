// As rotas e o menu do Eng ERP. Tela nova: uma linha aqui (o menu do topo, a seção acesa e as teclas
// Alt+número saem desta tabela, como no Comercial).

import type { RotaBase } from '$lib/roteador';
import Inicio from './telas/Inicio.svelte';
import Empresa from './telas/Empresa.svelte';
import Configuracoes from './telas/Configuracoes.svelte';
import Parceiros from './telas/Parceiros.svelte';
import Parceiro from './telas/Parceiro.svelte';
import CustosHora from './telas/CustosHora.svelte';
import Catalogo from './telas/Catalogo.svelte';
import Servico from './telas/Servico.svelte';
import Orcamentos from './telas/Orcamentos.svelte';
import Orcamento from './telas/Orcamento.svelte';
import Contratos from './telas/Contratos.svelte';
import Contrato from './telas/Contrato.svelte';
import OrdensServico from './telas/OrdensServico.svelte';
import OrdemServico from './telas/OrdemServico.svelte';
import Financeiro from './telas/Financeiro.svelte';
import EngCrm from './telas/EngCrm.svelte';
import Ajuda from './telas/Ajuda.svelte';
import Documentos from './telas/Documentos.svelte';
import Documento from './telas/Documento.svelte';
import Projetos from './telas/Projetos.svelte';
import MapaClientes from './telas/MapaClientes.svelte';
import Projeto from './telas/Projeto.svelte';

/** Os grupos do menu do topo do ERP, na ordem (crescem a cada versão; 1.2.1: "Vender" virou "Orçamentos e contratos" — vender é no Eng CRM). */
export const GRUPOS = [
  ['inicio', 'Início'],
  ['projetos', 'Projetos'],
  ['vender', 'Orçamentos e contratos'],
  ['executar', 'Ordens de serviço'],
  ['documentos', 'Documentos'],
  ['financeiro', 'Financeiro'],
  ['cadastros', 'Cadastros'],
  ['sistema', 'Sistema'],
] as const;

/** Um grupo do menu do ERP. */
export type GrupoErp = (typeof GRUPOS)[number][0];

/** Uma rota do ERP, com o item do menu dele. */
export interface RotaErp extends RotaBase {
  menu?: { grupo: GrupoErp; rotulo: string; icone: string; tecla?: string; ordem: number };
}

/** Todas as rotas do ERP (1.2: projetos, orçamentos, contratos, ordens de serviço, documentos, o Financeiro, cadastros e catálogo). */
export const ROTAS: RotaErp[] = [
  { padrao: '/', tela: Inicio, menu: { grupo: 'inicio', rotulo: 'Início', icone: 'inicio', tecla: '1', ordem: 10 } },
  { padrao: '/mapa', tela: MapaClientes, menu: { grupo: 'cadastros', rotulo: 'Mapa dos clientes', icone: 'mapa', ordem: 210 } },
  { padrao: '/projetos', tela: Projetos, menu: { grupo: 'projetos', rotulo: 'Projetos', icone: 'projeto', ordem: 50 } },
  { padrao: '/projetos/:id', tela: Projeto },
  { padrao: '/orcamentos', tela: Orcamentos, menu: { grupo: 'vender', rotulo: 'Orçamentos', icone: 'orcamento', tecla: '4', ordem: 100 } },
  { padrao: '/orcamentos/novo', tela: Orcamento },
  { padrao: '/orcamentos/novo/projeto/:projeto', tela: Orcamento, props: (p) => ({ projeto: Number(p.projeto) }) },
  { padrao: '/orcamentos/:id', tela: Orcamento },
  { padrao: '/contratos', tela: Contratos, menu: { grupo: 'vender', rotulo: 'Contratos', icone: 'contrato', tecla: '5', ordem: 110 } },
  { padrao: '/contratos/novo', tela: Contrato },
  { padrao: '/contratos/do-orcamento/:orcamento', tela: Contrato, props: (p) => ({ orcamento: Number(p.orcamento) }) },
  { padrao: '/contratos/:id', tela: Contrato },
  { padrao: '/crm', tela: EngCrm, menu: { grupo: 'vender', rotulo: 'Do Eng CRM', icone: 'funil', ordem: 90 } },
  { padrao: '/os', tela: OrdensServico, menu: { grupo: 'executar', rotulo: 'Ordens de serviço', icone: 'os', tecla: '6', ordem: 150 } },
  { padrao: '/os/nova', tela: OrdemServico },
  { padrao: '/os/nova/projeto/:projeto', tela: OrdemServico, props: (p) => ({ projeto: Number(p.projeto) }) },
  { padrao: '/os/do-contrato/:contrato', tela: OrdemServico, props: (p) => ({ contrato: Number(p.contrato) }) },
  { padrao: '/os/do-orcamento/:orcamento', tela: OrdemServico, props: (p) => ({ orcamento: Number(p.orcamento) }) },
  { padrao: '/os/:id', tela: OrdemServico },
  { padrao: '/documentos', tela: Documentos, menu: { grupo: 'documentos', rotulo: 'Documentos', icone: 'documentos', tecla: '0', ordem: 160 } },
  { padrao: '/documentos/:id', tela: Documento },
  { padrao: '/financeiro', tela: Financeiro, menu: { grupo: 'financeiro', rotulo: 'Financeiro', icone: 'financeiro', tecla: '7', ordem: 170 } },
  { padrao: '/clientes', tela: Parceiros, menu: { grupo: 'cadastros', rotulo: 'Clientes e fornecedores', icone: 'clientes', tecla: '2', ordem: 200 } },
  { padrao: '/clientes/novo', tela: Parceiro },
  { padrao: '/clientes/:id', tela: Parceiro },
  { padrao: '/catalogo', tela: Catalogo, menu: { grupo: 'cadastros', rotulo: 'Catálogo de serviços', icone: 'catalogo', tecla: '3', ordem: 300 } },
  { padrao: '/catalogo/novo', tela: Servico },
  { padrao: '/catalogo/:id', tela: Servico },
  { padrao: '/custo-hora', tela: CustosHora, menu: { grupo: 'cadastros', rotulo: 'Custo da hora', icone: 'financeiro', ordem: 400 } },
  { padrao: '/empresa', tela: Empresa, menu: { grupo: 'cadastros', rotulo: 'Dados da empresa', icone: 'empresa', tecla: '8', ordem: 800 } },
  { padrao: '/config', tela: Configuracoes, menu: { grupo: 'sistema', rotulo: 'Configurações', icone: 'config', tecla: '9', ordem: 900 } },
  { padrao: '/ajuda', tela: Ajuda, menu: { grupo: 'sistema', rotulo: 'Ajuda (F1)', icone: 'ajuda', ordem: 950 } },
];

/** O menu do topo: os grupos na ordem, cada um com as suas telas (grupo vazio sai). */
export function menuPorGrupo() {
  const itens = ROTAS.filter((r) => r.menu)
    .map((r) => ({ ...r.menu!, caminho: r.padrao }))
    .sort((a, b) => a.ordem - b.ordem);
  return GRUPOS.map(([id, rotulo]) => ({ id, rotulo, itens: itens.filter((i) => i.grupo === id) })).filter((g) => g.itens.length);
}
