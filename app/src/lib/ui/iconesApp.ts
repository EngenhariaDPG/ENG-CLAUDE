// Os ícones próprios das áreas (fase 19, F19-R03): o desenho e as cores em `icones-app.json` (duas camadas, 48×48;
// a cor forte e a suave de cada área, no claro e no escuro). O JSON é a única fonte: o `IconeApp` põe as quatro cores
// no próprio elemento (pelo CSSOM, que a política de segurança dos apps Tauri aceita; uma tag <style> criada na hora
// ela recusa) e o `app.css` escolhe as do tema (`.icone-app`). Usados nos blocos da tela Hoje (ERP e CRM), no menu e
// no Eng Campo.
import dados from './icones-app.json';

/** Um ícone: a família de cores, as áreas cheias e as linhas. */
export interface IconeApp {
  cor: string;
  f: string[];
  l: string[];
}

const icones = dados.icones as Record<string, IconeApp>;

/** Os nomes dos ícones desenhados. */
export const NOMES_ICONES_APP = Object.keys(icones);

/** As famílias de cores. */
export const CORES_APP = Object.keys(dados.cores);

/** As cores de uma família: a forte (linhas) e a suave (fundo), no claro e no escuro. */
export function coresApp(cor: string): { claro: string[]; escuro: string[] } | undefined {
  return (dados.cores as Record<string, { claro: string[]; escuro: string[] }>)[cor];
}

/** O desenho do ícone pelo nome (sem ele, nada: a tela cai no ícone comum). */
export const iconeApp = (nome: string): IconeApp | undefined => icones[nome];

/**
 * O ícone de cada tela pelo caminho do menu, no ERP e no CRM. Os caminhos que não estão aqui ficam sem ícone próprio.
 */
export const ICONE_DO_CAMINHO: Record<string, string> = {
  // ERP
  '/projetos': 'projetos',
  '/clientes': 'clientes',
  '/orcamentos': 'orcamentos',
  '/contratos': 'contratos',
  '/os': 'ordens',
  '/equipamentos': 'equipamentos',
  '/obras': 'obras',
  '/equipamentos/do-celular': 'celular',
  '/equipamentos/modelos': 'modelos',
  '/documentos': 'documentos',
  '/financeiro': 'financeiro',
  // CRM
  '/empresas': 'empresas',
  '/funil': 'funil',
  '/entradas': 'entradas',
  '/propostas': 'propostas',
  '/carteira': 'carteira',
  '/parceiros': 'parceiros',
  '/campanhas': 'campanhas',
  '/licitacoes': 'licitacoes',
  '/obras-cno': 'obras',
  '/radar': 'raio_x',
  '/email': 'email',
  '/vendas': 'resultados',
};
