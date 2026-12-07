// O que as telas dos modelos de checklist dividem (fase 11, F11-R02 a F11-R04): os rótulos dos formatos das
// perguntas, o catálogo dos blocos do relatório com o bloco novo de cada tipo, os dados que o bloco de dados e as
// variáveis `{chave}` conhecem (os mesmos de `CHAVES`, em `inspecao-base/src/pdf/layout.rs`) e as ações de lista
// (subir, descer, copiar, tirar) usadas nas perguntas, nas assinaturas e nos blocos.

import type {
  Alinhamento,
  Bloco,
  DadosModelo,
  EstiloTexto,
  FontePdf,
  Formato,
  ItemChecklistEquipamento,
  LayoutRelatorio,
} from '../../../gerado/api';

/** Os formatos da pergunta (F11-R01): rótulo e explicação curta. */
export const FORMATOS: [Formato, string, string][] = [
  ['conformidade', 'Conformidade', 'Conforme, não conforme ou não se aplica'],
  ['medicao', 'Medição', 'Um número com a unidade; fora da faixa é não conforme'],
  ['sim_nao', 'Sim ou não', 'A resposta diferente da certa é não conforme'],
  ['lista', 'Lista', 'Uma das opções (só informa)'],
  ['texto', 'Texto', 'Um texto (só informa)'],
];

/** Os dados da inspeção pela chave (o bloco de dados e as variáveis dos textos). */
export const CHAVES: [string, string][] = [
  ['cliente', 'Cliente'],
  ['obra', 'Obra'],
  ['construtora', 'Construtora'],
  ['endereco', 'Endereço da obra'],
  ['equipamento', 'Equipamento'],
  ['tipo', 'Tipo'],
  ['codigo', 'Código'],
  ['fabricante', 'Fabricante'],
  ['modelo', 'Modelo'],
  ['numero_serie', 'Número de série'],
  ['capacidade', 'Capacidade'],
  ['data', 'Data da inspeção'],
  ['inspecao', 'Inspeção'],
  ['inspetor', 'Responsável técnico'],
  ['crea', 'CREA'],
  ['empresa', 'Empresa'],
  ['proxima', 'Próxima inspeção'],
  ['observacoes', 'Observações'],
  // fase 12: os dados do laudo (vazios no relatório da inspeção)
  ['laudo', 'Laudo'],
  ['conclusao', 'Conclusão'],
  ['norma', 'Norma'],
];

/** As variáveis para a dica dos campos de texto: "{equipamento}, {data}…". */
export const VARIAVEIS = ['titulo', ...CHAVES.map(([c]) => c)].map((c) => `{${c}}`).join(', ');

/** As fontes do PDF (todo leitor de PDF tem). */
export const FONTES: [FontePdf, string][] = [
  ['helvetica', 'Helvetica (sem serifa)'],
  ['times', 'Times (com serifa)'],
  ['courier', 'Courier (máquina de escrever)'],
];

/** Os alinhamentos do título e da fileira de imagens. */
export const ALINHAMENTOS: [Alinhamento, string][] = [
  ['esquerda', 'À esquerda'],
  ['centro', 'No centro'],
  ['direita', 'À direita'],
  ['espalhado', 'Espalhadas (imagens)'],
];

/** A letra de uma parte: a fonte, o tamanho, a cor e o negrito. */
const letra = (fonte: FontePdf, tamanho: number, cor: string, negrito: boolean): EstiloTexto => ({ fonte, tamanho, cor, negrito });

/** As partes do relatório que o tema ajusta (F11-R07), com a faixa do tamanho de cada uma (a mesma do servidor). */
export const PARTES: { chave: 'titulos' | 'subtitulos' | 'texto'; rotulo: string; explicacao: string; min: number; max: number }[] = [
  { chave: 'titulos', rotulo: 'Títulos', explicacao: 'O título do cabeçalho e os blocos de título', min: 12, max: 28 },
  { chave: 'subtitulos', rotulo: 'Subtítulos', explicacao: 'O título de cada bloco, as seções e os grupos das pendências', min: 9, max: 18 },
  { chave: 'texto', rotulo: 'Texto comum', explicacao: 'Os dados, as perguntas, as observações e o rodapé', min: 8, max: 12 },
];

/** O que o tema dá ao relatório: a cor principal e a letra de cada parte. */
export type Tema = Pick<LayoutRelatorio, 'tema' | 'cor' | 'titulos' | 'subtitulos' | 'texto'>;

/** Os temas prontos (F11-R07): o Denys escolhe um e ajusta as partes. O primeiro é o relatório de sempre. */
export const TEMAS: { nome: string; aplicar: () => Tema }[] = [
  {
    nome: 'Padrão azul',
    aplicar: () => ({ tema: 'Padrão azul', cor: '#3b82f6', titulos: letra('helvetica', 16, '#111827', true), subtitulos: letra('helvetica', 12, '#111827', true), texto: letra('helvetica', 10, '#111827', false) }),
  },
  {
    nome: 'Técnico verde',
    aplicar: () => ({ tema: 'Técnico verde', cor: '#0f766e', titulos: letra('helvetica', 18, '#0f766e', true), subtitulos: letra('helvetica', 12, '#134e4a', true), texto: letra('helvetica', 10, '#1f2937', false) }),
  },
  {
    nome: 'Clássico com serifa',
    aplicar: () => ({ tema: 'Clássico com serifa', cor: '#1f2937', titulos: letra('times', 20, '#111827', true), subtitulos: letra('times', 13, '#374151', true), texto: letra('times', 11, '#111827', false) }),
  },
  {
    nome: 'Sóbrio cinza',
    aplicar: () => ({ tema: 'Sóbrio cinza', cor: '#6b7280', titulos: letra('helvetica', 15, '#374151', true), subtitulos: letra('helvetica', 11, '#4b5563', true), texto: letra('helvetica', 9.5, '#111827', false) }),
  },
  {
    nome: 'Segurança vermelho',
    aplicar: () => ({ tema: 'Segurança vermelho', cor: '#b91c1c', titulos: letra('helvetica', 18, '#b91c1c', true), subtitulos: letra('helvetica', 12, '#7f1d1d', true), texto: letra('helvetica', 10, '#111827', false) }),
  },
  {
    nome: 'Laranja de obra',
    aplicar: () => ({ tema: 'Laranja de obra', cor: '#ea580c', titulos: letra('helvetica', 18, '#c2410c', true), subtitulos: letra('helvetica', 12, '#9a3412', true), texto: letra('helvetica', 10, '#1c1917', false) }),
  },
  {
    nome: 'Máquina de escrever',
    aplicar: () => ({ tema: 'Máquina de escrever', cor: '#111827', titulos: letra('courier', 16, '#111827', true), subtitulos: letra('courier', 12, '#111827', true), texto: letra('courier', 9.5, '#111827', false) }),
  },
];

/** O tipo de um bloco ("cabecalho", "imagens"…). */
export type TipoBloco = Bloco['bloco'];

/** O catálogo dos blocos: o rótulo, a explicação e o bloco novo com os valores de partida. */
export const BLOCOS: { tipo: TipoBloco; rotulo: string; explicacao: string; novo: () => Bloco; soLaudo?: boolean }[] = [
  {
    tipo: 'cabecalho', rotulo: 'Cabeçalho', explicacao: 'Uma imagem à esquerda, o título e a linha de baixo ao lado',
    novo: () => ({ bloco: 'cabecalho', imagem: 'logo_empresa', titulo: '{titulo}', subtitulo: '{empresa}' }),
  },
  {
    tipo: 'imagens', rotulo: 'Imagens', explicacao: 'Até três imagens lado a lado',
    novo: () => ({ bloco: 'imagens', imagens: [{ origem: 'logo_empresa', altura: 40 }], alinhamento: 'esquerda' }),
  },
  { tipo: 'titulo', rotulo: 'Título', explicacao: 'Um texto grande', novo: () => ({ bloco: 'titulo', texto: 'Relatório de inspeção', tamanho: 16, alinhamento: 'centro' }) },
  { tipo: 'dados', rotulo: 'Dados', explicacao: 'Os dados da inspeção em colunas', novo: () => ({ bloco: 'dados', titulo: null, chaves: [], colunas: 1 }) },
  {
    tipo: 'checklist', rotulo: 'Checklist', explicacao: 'As perguntas com as respostas',
    novo: () => ({ bloco: 'checklist', titulo: 'Checklist', por_secao: true, referencia: true, observacao: true, fotos: true, resumo: true }),
  },
  { tipo: 'pendencias', rotulo: 'Pendências', explicacao: 'As novas, as que continuam e as corrigidas', novo: () => ({ bloco: 'pendencias', titulo: 'Pendências' }) },
  // fase 14 (F14-R01): a lista curta do que ficou pendente, no fim
  {
    tipo: 'resumo_pendencias', rotulo: 'Resumo das pendências', explicacao: 'A lista numerada das pendências em aberto',
    novo: () => ({ bloco: 'resumo_pendencias', titulo: 'Resumo das pendências' }),
  },
  { tipo: 'fotos', rotulo: 'Fotos', explicacao: 'Todas as fotos juntas, com o número da pergunta', novo: () => ({ bloco: 'fotos', titulo: 'Fotos', por_linha: 3 }) },
  { tipo: 'texto', rotulo: 'Texto', explicacao: 'Um texto livre (aceita as variáveis)', novo: () => ({ bloco: 'texto', titulo: null, texto: '' }) },
  { tipo: 'assinaturas', rotulo: 'Assinaturas', explicacao: 'As assinaturas da inspeção', novo: () => ({ bloco: 'assinaturas', titulo: 'Assinaturas', colunas: 2 }) },
  // fase 12 (F12-R02): só no laudo (o relatório vai para o Eng Campo 1.3, que não conhece o bloco)
  {
    tipo: 'conclusao', rotulo: 'Conclusão', explicacao: 'A situação do laudo, o parecer e as recomendações', soLaudo: true,
    novo: () => ({ bloco: 'conclusao', titulo: 'Conclusão' }),
  },
  { tipo: 'linha', rotulo: 'Linha', explicacao: 'Um filete de margem a margem', novo: () => ({ bloco: 'linha' }) },
  { tipo: 'pagina', rotulo: 'Página nova', explicacao: 'O resto começa na página seguinte', novo: () => ({ bloco: 'pagina' }) },
];

/** O rótulo de um tipo de bloco. */
export const rotuloDoBloco = (t: TipoBloco) => BLOCOS.find((b) => b.tipo === t)?.rotulo ?? t;

/** O relatório de sempre (o mesmo de `Layout::padrao`). */
export function relatorioPadrao(): LayoutRelatorio {
  const de = (t: TipoBloco) => BLOCOS.find((b) => b.tipo === t)!.novo();
  return {
    ...TEMAS[0].aplicar(),
    rodape: null,
    blocos: [
      de('cabecalho'),
      de('dados'),
      de('checklist'),
      de('pendencias'),
      { bloco: 'texto', titulo: 'Observações', texto: '{observacoes}' },
      de('resumo_pendencias'),
      de('assinaturas'),
    ],
  };
}

/** O laudo de sempre (o mesmo de `Layout::laudo_padrao`, F12-R02). */
export function laudoPadrao(): LayoutRelatorio {
  const texto = (titulo: string, texto: string): Bloco => ({ bloco: 'texto', titulo, texto });
  return {
    ...TEMAS[0].aplicar(),
    rodape: null,
    blocos: [
      { bloco: 'cabecalho', imagem: 'logo_empresa', titulo: 'Laudo técnico {laudo}', subtitulo: '{empresa}' },
      { bloco: 'dados', titulo: null, chaves: [], colunas: 1 },
      texto('Objetivo', 'Avaliar as condições de segurança e de operação do equipamento {equipamento}, instalado na obra {obra}, a partir da inspeção {inspecao} de {data}.'),
      texto('Normas de referência', '{norma}'),
      texto('Metodologia', 'Inspeção visual e funcional do equipamento, com as medições e o registro fotográfico, pelo checklist do modelo.'),
      { bloco: 'checklist', titulo: 'Resultado da inspeção', por_secao: true, referencia: true, observacao: true, fotos: false, resumo: true },
      { bloco: 'pendencias', titulo: 'Não conformidades' },
      { bloco: 'conclusao', titulo: 'Conclusão' },
      { bloco: 'fotos', titulo: 'Registro fotográfico', por_linha: 3 },
      { bloco: 'assinaturas', titulo: 'Assinaturas', colunas: 2 },
    ],
  };
}

/** O modelo novo: uma pergunta vazia, a assinatura do RT e o relatório de sempre. */
export function modeloNovo(): DadosModelo {
  return {
    nome: '',
    norma: null,
    descricao: null,
    itens: [perguntaNova()],
    assinaturas: [{ papel: 'Responsável técnico', obrigatoria: true }],
    relatorio: relatorioPadrao(),
    laudo: laudoPadrao(),
  };
}

/** Uma pergunta nova de conformidade (o id vazio: o servidor dá um livre). */
export const perguntaNova = (secao: string | null = null): ItemChecklistEquipamento => ({ id: '', texto: '', formato: 'conformidade', secao, opcoes: [] });

/** Sobe (-1) ou desce (+1) o item `k` da lista; fora dos limites, não muda. */
export function mover<T>(lista: T[], k: number, passo: -1 | 1): T[] {
  const j = k + passo;
  if (j < 0 || j >= lista.length) return lista;
  const nova = [...lista];
  [nova[k], nova[j]] = [nova[j], nova[k]];
  return nova;
}

/** Copia o item `k` logo abaixo dele (a pergunta copiada perde o id: o servidor dá outro). */
export function copiar<T>(lista: T[], k: number, limpar: (t: T) => T = (t) => t): T[] {
  // JSON e não structuredClone: o item é um proxy do $state do Svelte, que o structuredClone recusa
  const copia = limpar(JSON.parse(JSON.stringify(lista[k])) as T);
  return [...lista.slice(0, k + 1), copia, ...lista.slice(k + 1)];
}

/** Tira o item `k`. */
export const tirar = <T>(lista: T[], k: number): T[] => lista.filter((_, j) => j !== k);

/** O nome de uma origem de imagem para a tela. */
export function nomeDaOrigem(origem: string, biblioteca: { id: number; nome: string }[]): string {
  if (origem === 'logo_empresa') return 'Logo da empresa (ajustes)';
  if (origem === 'logo_cliente') return 'Logo do cliente do equipamento';
  const id = Number(origem.replace('biblioteca:', ''));
  return biblioteca.find((b) => b.id === id)?.nome ?? `Imagem ${id}`;
}

/** O arquivo como endereço `data:` (PNG e JPEG sem reduzir: o logo guarda a transparência). */
export function lerComoEndereco(arquivo: File): Promise<string> {
  return new Promise((resolver, falhar) => {
    const leitor = new FileReader();
    leitor.onload = () => resolver(String(leitor.result));
    leitor.onerror = () => falhar(leitor.error);
    leitor.readAsDataURL(arquivo);
  });
}

/** O maior arquivo de imagem aceito na tela (o servidor aceita até 15 MB; o relatório não precisa de mais). */
export const IMAGEM_MAXIMA = 5 * 1024 * 1024;
