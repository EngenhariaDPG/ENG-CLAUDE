import type { Rota } from '$lib/roteador';
import Configuracoes from './telas/Configuracoes.svelte';
import RelatorioFuncionamento from './telas/RelatorioFuncionamento.svelte';

/** Rotas do módulo Sistema (configurações). */
export const rotas: Rota[] = [
  // 2.42 (ADR 0049): as Configurações saíram do menu e abrem pela engrenagem da barra do topo; o
  // catálogo de serviços e a tabela de obrigações são páginas delas (com caminho próprio, para os links)
  {
    padrao: '/config',
    tela: Configuracoes,
    paleta: 'Configurações',
    props: (_p, ctx) => ({ status: ctx?.status, onalterado: ctx?.recarregarStatus }),
  },
  {
    padrao: '/config/servicos',
    tela: Configuracoes,
    secao: 'config',
    paleta: 'Catálogo de serviços',
    props: (_p, ctx) => ({ status: ctx?.status, onalterado: ctx?.recarregarStatus, pagina: 'servicos' }),
  },
  {
    padrao: '/config/obrigacoes',
    tela: Configuracoes,
    secao: 'config',
    paleta: 'Tabela de obrigações por atividade (CNAE)',
    props: (_p, ctx) => ({ status: ctx?.status, onalterado: ctx?.recarregarStatus, pagina: 'obrigacoes' }),
  },
  // fase 26 (F26-R01): o relatório de funcionamento abre pelas Configurações › Sistema e pela paleta
  {
    padrao: '/relatorio-funcionamento',
    tela: RelatorioFuncionamento,
    secao: 'config',
    paleta: 'Relatório de funcionamento: o que funciona e o que não funciona (bases, cruzamentos, fontes)',
  },
];
