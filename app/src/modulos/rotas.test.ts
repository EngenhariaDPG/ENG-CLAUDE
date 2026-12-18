import { describe, expect, it } from 'vitest';
import { casar } from '$lib/roteador';
import { ROTAS, abasDoConjunto, menu, menuPorGrupo, teclasDasAbas } from './rotas';
import EmpresaFicha from './base/telas/EmpresaFicha.svelte';
import Carteira from './crm/telas/Carteira.svelte';
import Entradas from './crm/telas/Entradas.svelte';
import Parceiros from './crm/telas/Parceiros.svelte';
import Licitacoes from './prospeccao/telas/Licitacoes.svelte';
import ObrasCno from './prospeccao/telas/ObrasCno.svelte';
import SetoresCidade from './prospeccao/telas/SetoresCidade.svelte';
import BaseReceita from './prospeccao/telas/BaseReceita.svelte';
import Empresas from './base/telas/Empresas.svelte';
import Agenda from './base/telas/Agenda.svelte';
import Cadastros from './base/telas/Cadastros.svelte';
import Funil from './crm/telas/Funil.svelte';
import OportunidadeVer from './crm/telas/OportunidadeVer.svelte';
import Propostas from './crm/telas/Propostas.svelte';
import PropostaVer from './crm/telas/PropostaVer.svelte';
import Campanhas from './prospeccao/telas/Campanhas.svelte';
import Personas from './prospeccao/telas/Personas.svelte';
import CampanhaNova from './prospeccao/telas/CampanhaNova.svelte';
import CampanhaVer from './prospeccao/telas/CampanhaVer.svelte';
import LeadVer from './prospeccao/telas/LeadVer.svelte';
import Email from './prospeccao/telas/Email.svelte';
import Vendas from './prospeccao/telas/Vendas.svelte';
import HipoteseVer from './prospeccao/telas/HipoteseVer.svelte';
import Radar from './prospeccao/telas/Radar.svelte';
import Configuracoes from './sistema/telas/Configuracoes.svelte';
import RelatorioFuncionamento from './sistema/telas/RelatorioFuncionamento.svelte';
import Painel from './painel/telas/Painel.svelte';

// O roteamento da 2.18 (a cadeia de `if` do App.svelte), caso a caso.
const CASOS: [string, unknown, Record<string, unknown>][] = [
  ['/', Painel, {}],
  ['/empresas/12', EmpresaFicha, { id: 12 }],
  ['/empresas', Empresas, {}],
  ['/empresas?novo=1', Empresas, {}],
  ['/funil', Funil, {}],
  ['/oportunidades/3', OportunidadeVer, { id: 3 }],
  ['/propostas/5', PropostaVer, { id: 5 }],
  ['/propostas', Propostas, {}],
  ['/campanhas/nova', CampanhaNova, {}],
  ['/campanhas/2', CampanhaVer, { id: 2 }],
  ['/campanhas', Campanhas, {}],
  ['/personas', Personas, {}],
  ['/leads/9', LeadVer, { id: 9 }],
  ['/email', Email, {}],
  ['/agenda', Agenda, {}],
  ['/vendas/hipoteses/6', HipoteseVer, { id: 6 }],
  ['/vendas', Vendas, {}],
  ['/vendas/qualquer', Vendas, {}],
  ['/radar', Radar, {}],
  ['/cadastros', Cadastros, {}],
  ['/config/servicos', Configuracoes, { pagina: 'servicos' }],
  ['/config/obrigacoes', Configuracoes, { pagina: 'obrigacoes' }],
  ['/relatorio-funcionamento', RelatorioFuncionamento, {}],
  ['/carteira', Carteira, {}],
  ['/entradas', Entradas, {}],
  ['/parceiros', Parceiros, {}],
  ['/licitacoes', Licitacoes, {}],
  ['/obras-cno', ObrasCno, {}],
  ['/setores-cidade', SetoresCidade, {}],
  ['/base-receita', BaseReceita, {}],
  ['/config', Configuracoes, {}],
  ['/config?secao=ia', Configuracoes, {}],
];

describe('roteador por tabela', () => {
  it.each(CASOS)('%s', (caminho, tela, props) => {
    const r = casar(ROTAS, caminho);
    expect(r?.rota.tela).toBe(tela);
    for (const [k, v] of Object.entries(props)) expect(r?.props[k]).toBe(v);
  });

  it('rota que não existe não casa (nem as dos módulos que saíram, ADR 0025)', () => {
    expect(casar(ROTAS, '/nada')).toBeNull();
    for (const c of ['/projetos', '/os/4', '/documentos', '/equipamentos', '/financeiro', '/contratos', '/obrigacoes', '/futuro', '/fluxos']) {
      expect(casar(ROTAS, c)).toBeNull();
    }
  });

  it('cada rota de detalhe acende a seção do menu dela', () => {
    expect(casar(ROTAS, '/oportunidades/3')?.rota.secao).toBe('funil');
    expect(casar(ROTAS, '/leads/9')?.rota.secao).toBe('campanhas');
    expect(casar(ROTAS, '/campanhas/nova')?.rota.secao).toBe('campanhas');
  });

  it('o menu sai da tabela, na ordem, com as teclas (2.42: a Agenda guarda o Alt+2 como aba)', () => {
    expect(menu().map((m) => m.caminho)).toEqual([
      '/', '/empresas', '/entradas', '/funil', '/campanhas', '/licitacoes', '/obras-cno', '/setores-cidade', '/base-receita', '/radar', '/propostas', '/carteira', '/parceiros', '/vendas', '/email',
    ]);
    const teclas = Object.fromEntries(menu().filter((m) => m.tecla).map((m) => [m.tecla, m.caminho]));
    expect(teclas).toEqual({
      '1': '/', '3': '/empresas', '4': '/funil', '7': '/entradas', '8': '/licitacoes', '5': '/propostas', '6': '/carteira', '9': '/campanhas', '0': '/vendas',
    });
    expect(teclasDasAbas()).toEqual([{ tecla: '2', caminho: '/agenda' }]);
  });

  it('o menu do topo segue o uso (2.42, ADR 0049): sem "Cadastros", configurações na engrenagem', () => {
    const g = menuPorGrupo();
    expect(g.map((x) => [x.id, x.itens.map((i) => i.caminho)])).toEqual([
      ['hoje', ['/']],
      ['vender', ['/entradas', '/funil', '/propostas', '/carteira']],
      ['clientes', ['/empresas', '/parceiros']],
      ['prospectar', ['/campanhas', '/licitacoes', '/obras-cno', '/setores-cidade', '/base-receita', '/radar', '/email']],
      ['resultados', ['/vendas']],
    ]);
    // grupo sem tela do programa some
    expect(menuPorGrupo((c) => c !== '/vendas').map((x) => x.id)).not.toContain('resultados');
    // as páginas das Configurações acendem a engrenagem
    expect(casar(ROTAS, '/config/servicos')?.rota.secao).toBe('config');
    expect(casar(ROTAS, '/config?secao=ia')?.rota.secao).toBe('config');
  });

  it('as telas que servem a outra viram abas dela, e acendem o item dela no menu (2.42)', () => {
    const abas = (g: string) => abasDoConjunto(g).map((a) => [a.caminho, a.rotulo]);
    expect(abas('/')).toEqual([['/', 'Hoje'], ['/agenda', 'Agenda']]);
    expect(abas('/empresas')).toEqual([['/empresas', 'Lista'], ['/mapa', 'Mapa']]);
    expect(abas('/campanhas')).toEqual([['/campanhas', 'Campanhas'], ['/personas', 'Personas'], ['/cadastros', 'Setores']]);
    expect(casar(ROTAS, '/mapa')?.rota.secao).toBe('empresas');
    expect(casar(ROTAS, '/personas')?.rota.secao).toBe('campanhas');
    expect(casar(ROTAS, '/cadastros')?.rota.secao).toBe('campanhas');
    expect(casar(ROTAS, '/agenda')?.rota.secao).toBe('');
    // o detalhe de uma campanha não leva as abas (só a lista)
    expect(casar(ROTAS, '/campanhas/2')?.rota.aba).toBeUndefined();
  });

    it('não há duas rotas com o mesmo padrão', () => {
    const p = ROTAS.map((r) => r.padrao);
    expect(new Set(p).size).toBe(p.length);
  });
});
