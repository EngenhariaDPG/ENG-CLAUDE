// Os ícones próprios das áreas (fase 19, F19-R03): o desenho e as cores em `icones-app.json` (duas camadas, 48×48;
// a cor forte e a suave de cada área, no claro e no escuro). As cores viram as variáveis `--app-<cor>` e
// `--app-<cor>-suave`, postas na página uma vez (`cssDasCores`): o JSON é a única fonte. Usados nos blocos da tela
// Hoje (ERP e CRM), no menu e no Eng Campo.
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

/** As variáveis das cores das áreas, no claro (`:root`) e no escuro (`:root.dark`). */
export function cssDasCores(): string {
  const cores = dados.cores as Record<string, { claro: string[]; escuro: string[] }>;
  const vars = (tema: 'claro' | 'escuro') =>
    Object.entries(cores).map(([n, c]) => `--app-${n}: ${c[tema][0]}; --app-${n}-suave: ${c[tema][1]};`).join(' ');
  return `:root { ${vars('claro')} } :root.dark { ${vars('escuro')} }`;
}

// põe as cores na página uma vez (fora do navegador, nos testes, não há página)
if (typeof document !== 'undefined' && !document.getElementById('cores-app')) {
  const s = document.createElement('style');
  s.id = 'cores-app';
  s.textContent = cssDasCores();
  document.head.appendChild(s);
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
