// Formatação brasileira: R$ 1.234,56 · dd/mm/aaaa · CNPJ · telefone. Sem regra de negócio aqui.

import type { Canal, Classificacao, EtapaLead, StatusCampanha, TomCampanha } from './tipos';

/** `Object.entries` que mantém o tipo das chaves (os rótulos dos estados vindos do Rust). */
export function entradas<K extends string, V>(r: Record<K, V>): [K, V][] {
  return Object.entries(r) as [K, V][];
}

const fmtMoeda = new Intl.NumberFormat('pt-BR', { style: 'currency', currency: 'BRL' });
const fmtNumero = new Intl.NumberFormat('pt-BR', { maximumFractionDigits: 3 });

export function moeda(v: string | number | null | undefined): string {
  if (v === null || v === undefined || v === '') return '—';
  const n = typeof v === 'number' ? v : Number(v);
  return Number.isFinite(n) ? fmtMoeda.format(n).replace(/ /g, ' ') : '—';
}

/** Valor compacto para cards: R$ 12,5 mil. */
export function moedaCurta(v: string | number | null | undefined): string {
  const n = Number(v ?? 0);
  if (Math.abs(n) >= 1_000_000) return `R$ ${(n / 1_000_000).toLocaleString('pt-BR', { maximumFractionDigits: 1 })} mi`;
  if (Math.abs(n) >= 10_000) return `R$ ${(n / 1000).toLocaleString('pt-BR', { maximumFractionDigits: 1 })} mil`;
  return moeda(n);
}

export function numero(v: string | number | null | undefined): string {
  if (v === null || v === undefined || v === '') return '';
  return fmtNumero.format(Number(v));
}

/** "2026-10-13" ou "2026-10-13T09:00:00" → "13/10/2026". */
export function data(d: string | null | undefined): string {
  if (!d) return '—';
  const [a, m, dia] = d.slice(0, 10).split('-');
  return `${dia}/${m}/${a}`;
}

export function dataHora(d: string | null | undefined): string {
  if (!d) return '—';
  return `${data(d)} ${d.slice(11, 16)}`;
}

export function hojeISO(): string {
  const d = new Date();
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
}

export function agoraISO(): string {
  const d = new Date();
  return `${hojeISO()}T${String(d.getHours()).padStart(2, '0')}:${String(d.getMinutes()).padStart(2, '0')}:00`;
}

export function somarDias(iso: string, dias: number): string {
  const [a, m, d] = iso.split('-').map(Number);
  const dt = new Date(a, m - 1, d + dias);
  return `${dt.getFullYear()}-${String(dt.getMonth() + 1).padStart(2, '0')}-${String(dt.getDate()).padStart(2, '0')}`;
}

/** Dias entre hoje e a data (negativo = passado). */
export function diasAte(iso: string | null | undefined): number | null {
  if (!iso) return null;
  const [a, m, d] = iso.slice(0, 10).split('-').map(Number);
  const alvo = new Date(a, m - 1, d).getTime();
  const h = new Date();
  const hoje = new Date(h.getFullYear(), h.getMonth(), h.getDate()).getTime();
  return Math.round((alvo - hoje) / 86_400_000);
}

export function relativo(iso: string | null | undefined): string {
  const n = diasAte(iso);
  if (n === null) return '—';
  if (n === 0) return 'hoje';
  if (n === 1) return 'amanhã';
  if (n === -1) return 'ontem';
  return n > 0 ? `em ${n} dias` : `há ${-n} dias`;
}

export function soDigitos(s: string | null | undefined): string {
  return (s ?? '').replace(/\D/g, '');
}

/** CNPJ só com letras maiúsculas e números (o CNPJ alfanumérico tem letras nas 12 primeiras posições). */
export function soCnpj(s: string | null | undefined): string {
  return (s ?? '').replace(/[^0-9a-zA-Z]/g, '').toUpperCase();
}

/** Confere os dígitos verificadores do CNPJ (numérico ou alfanumérico). */
export function cnpjValido(c: string | null | undefined): boolean {
  const d = soCnpj(c);
  if (d.length !== 14 || !/^[0-9A-Z]{12}[0-9]{2}$/.test(d) || /^(.)\1+$/.test(d)) return false;
  const n = [...d].map((x) => x.charCodeAt(0) - 48);
  const dv = (len: number) => {
    const pesos = len === 12 ? [5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2] : [6, 5, 4, 3, 2, 9, 8, 7, 6, 5, 4, 3, 2];
    const r = n.slice(0, len).reduce((s, v, i) => s + v * pesos[i], 0) % 11;
    return r < 2 ? 0 : 11 - r;
  };
  return dv(12) === n[12] && dv(13) === n[13];
}

export function cnpj(c: string | null | undefined): string {
  const d = soCnpj(c);
  if (d.length !== 14) return c ?? '';
  return `${d.slice(0, 2)}.${d.slice(2, 5)}.${d.slice(5, 8)}/${d.slice(8, 12)}-${d.slice(12)}`;
}

export function telefone(t: string | null | undefined): string {
  const d = soDigitos(t);
  if (d.length === 11) return `(${d.slice(0, 2)}) ${d.slice(2, 7)}-${d.slice(7)}`;
  if (d.length === 10) return `(${d.slice(0, 2)}) ${d.slice(2, 6)}-${d.slice(6)}`;
  return t ?? '';
}

export function cep(c: string | null | undefined): string {
  const d = soDigitos(c);
  return d.length === 8 ? `${d.slice(0, 5)}-${d.slice(5)}` : (c ?? '');
}

/** Máscara progressiva de CNPJ enquanto digita. */
export function mascaraCnpj(v: string): string {
  const d = soCnpj(v).slice(0, 14);
  let s = d.slice(0, 2);
  if (d.length > 2) s += '.' + d.slice(2, 5);
  if (d.length > 5) s += '.' + d.slice(5, 8);
  if (d.length > 8) s += '/' + d.slice(8, 12);
  if (d.length > 12) s += '-' + d.slice(12);
  return s;
}

export function mascaraTelefone(v: string): string {
  const d = soDigitos(v).slice(0, 11);
  if (d.length <= 2) return d.length ? `(${d}` : '';
  if (d.length <= 6) return `(${d.slice(0, 2)}) ${d.slice(2)}`;
  if (d.length <= 10) return `(${d.slice(0, 2)}) ${d.slice(2, 6)}-${d.slice(6)}`;
  return `(${d.slice(0, 2)}) ${d.slice(2, 7)}-${d.slice(7)}`;
}

/**
 * Converte o que o usuário digitou ("1.234,56", "1234,5", "1234.56", "R$ 10") para o
 * decimal que o Rust espera ("1234.56"). Retorna null se não for número.
 */
export function paraDecimal(s: string | null | undefined): string | null {
  if (s === null || s === undefined) return null;
  let t = String(s).replace(/R\$|\s/g, '');
  if (!t) return null;
  if (t.includes(',')) t = t.replace(/\./g, '').replace(',', '.');
  // "4.800" e "1.234.567" são milhares no padrão brasileiro
  else if (/^-?\d{1,3}(\.\d{3})+$/.test(t)) t = t.replace(/\./g, '');
  if (!/^-?\d+(\.\d+)?$/.test(t)) return null;
  return t;
}

/** Decimal do Rust → texto para campo de edição ("1234.5" → "1.234,50"). */
export function decimalParaInput(v: string | null | undefined, casas = 2): string {
  if (v === null || v === undefined || v === '') return '';
  const n = Number(v);
  return n.toLocaleString('pt-BR', { minimumFractionDigits: casas, maximumFractionDigits: Math.max(casas, 3) });
}

// ------------------------------------------------------------------ rótulos

export const ESTAGIOS: Record<string, string> = {
  prospeccao: 'Prospecção',
  qualificacao: 'Qualificação',
  visita_tecnica: 'Visita técnica',
  proposta: 'Proposta',
  negociacao: 'Negociação',
  ganha: 'Ganha',
  perdida: 'Perdida',
};

/** De onde veio a oportunidade (obrigatório). */
export const ORIGENS_COMERCIAIS: Record<string, string> = {
  campanha: 'Campanha',
  indicacao: 'Indicação',
  parceiro: 'Parceiro',
  procura: 'Cliente procurou',
  cliente_antigo: 'Cliente antigo',
  renovacao: 'Renovação',
  recorrente: 'Contrato recorrente',
  licitacao: 'Licitação',
  obra_cno: 'Obra nova (CNO)',
  outro: 'Outro',
};

export const TIPOS_TAREFA: Record<string, string> = {
  manual: 'Tarefa',
  followup_proposta: 'Follow-up de proposta',
  proposta_vencida: 'Proposta vencida',
  inicio_venda: 'Preparar o início',
  emitir_art: 'Emitir ART',
  emitir_nota: 'Emitir nota fiscal',
  cobranca: 'Cobrança',
  renovacao: 'Renovação',
  proximo_servico: 'Próximo serviço',
  pedir_indicacao: 'Pedir indicação',
  primeiro_contato: 'Primeiro contato',
  responder_procura: 'Responder cliente',
  responder_entrada: 'Responder contato que chegou',
  agradecer_parceiro: 'Agradecer a indicação',
  proxima_atividade: 'Próxima atividade',
  retorno_lead: 'Retorno combinado',
  followup_lead: 'Toque da cadência',
  ligar_lead: 'Ligar para o lead',
  responder_email: 'Responder e-mail',
  lead_interessado: 'Lead interessado',
  decidir_piloto: 'Decidir piloto',
  revisao_comercial: 'Revisão comercial',
  questionario_uso: 'Questionário',
  renovar_contrato: 'Renovar contrato',
  contrato_vencido: 'Contrato vencido',
  reajuste_contrato: 'Reajuste de contrato',
  obrigacao: 'Obrigação do escritório',
  raio_x: 'Raio-X do cliente',
};

export const TIPOS_MOTIVO: Record<string, string> = {
  obrigacao_fiscalizada: 'Obrigação fiscalizada',
  exigencia_terceiro: 'Exigência de terceiro',
  evento: 'Evento',
  ganho_dinheiro: 'Ganho de dinheiro',
  obrigacao_sem_fiscalizacao: 'Obrigação sem fiscalização',
  seria_bom: 'Seria bom ter',
};

export const FORCA_TIPO_MOTIVO: Record<string, number> = {
  obrigacao_fiscalizada: 5,
  exigencia_terceiro: 4,
  evento: 4,
  ganho_dinheiro: 3,
  obrigacao_sem_fiscalizacao: 2,
  seria_bom: 1,
};

export const TIPOS_EVIDENCIA: Record<string, string> = {
  venda_propria: 'Já vendi para esse segmento (+15)',
  pedido_orcamento: 'Recebi pedido de orçamento (+10)',
  fiscalizacao_noticia: 'Fiscalização ou notícia (+10)',
  concorrente: 'Concorrente anunciando (+5)',
  conversa_dor: 'Conversa confirmando a dor (+10)',
  piloto_bom: 'Piloto com bom resultado (+25)',
  contra: 'Evidência contra (−10 a −25)',
};

export const SITUACOES_HIPOTESE: Record<string, string> = {
  ideia: 'Ideia',
  em_piloto: 'Em piloto',
  validada: 'Validada',
  ajustar: 'Ajustar',
  abandonada: 'Abandonada',
};

export const SUGESTOES_PILOTO: Record<string, string> = {
  em_andamento: 'Em andamento',
  escalar: 'Escalar',
  ajustar: 'Ajustar',
  abandonar: 'Abandonar',
  decidido: 'Decidido',
};

export const RESULTADOS_CONTATO: Record<string, string> = {
  enviado: 'Mensagem enviada',
  sem_resposta: 'Sem resposta',
  interessado: 'Interessado',
  retornar: 'Pediu retorno depois',
  sem_interesse: 'Sem interesse',
  nao_contatar: 'Não contatar mais',
};

export const MOTIVOS_PERDA: Record<string, string> = {
  preco: 'Preço',
  prazo: 'Prazo',
  concorrente: 'Concorrente',
  desistencia: 'Cliente desistiu',
  sem_retorno: 'Sem retorno',
  outro: 'Outro',
};

export const STATUS_PROPOSTA: Record<string, string> = {
  rascunho: 'Rascunho',
  enviada: 'Enviada',
  aceita: 'Aceita',
  recusada: 'Recusada',
  expirada: 'Expirada',
  substituida: 'Substituída',
};

export const TIPO_ATIVIDADE: Record<string, string> = {
  ligacao: 'Ligação',
  whatsapp: 'WhatsApp',
  email: 'E-mail',
  visita: 'Visita',
  reuniao: 'Reunião',
  tarefa: 'Tarefa',
  nota: 'Nota',
};

export const ORIGENS: Record<string, string> = {
  indicacao: 'Indicação',
  google_ads: 'Google Ads',
  site: 'Site',
  whatsapp: 'WhatsApp',
  instaladores: 'Comunidade de instaladores',
  prospeccao_ativa: 'Prospecção ativa',
  cliente_antigo: 'Cliente antigo',
  importacao: 'Importação',
  campanha: 'Campanha (prospecção)',
  outro: 'Outro',
};

export function rotulo(mapa: Record<string, string>, chave: string | null | undefined): string {
  if (!chave) return '—';
  return mapa[chave] ?? chave;
}

// a cor de situação é uma das cinco de `situacao.ts` (fase 6, F6-R01)
export type Tom = import('./situacao').Cor;

/** A cor de cada situação do CRM (exportada para o teste das cinco cores). */
export const TONS: Record<string, Tom> = {
  prospeccao: 'cinza',
  qualificacao: 'azul',
  visita_tecnica: 'azul',
  ideia: 'cinza',
  em_piloto: 'azul',
  validada: 'verde',
  ajustar: 'amarelo',
  abandonada: 'cinza',
  em_andamento: 'azul',
  escalar: 'verde',
  abandonar: 'vermelho',
  pendente: 'azul',
  fila: 'azul',
  enviado: 'azul',
  erro: 'vermelho',
  confirmado: 'verde',
  ignorado: 'cinza',
  interessado: 'verde',
  retornar: 'amarelo',
  sem_interesse: 'cinza',
  sair: 'vermelho',
  auto_resposta: 'cinza',
  descartada: 'cinza',
  proposta: 'azul',
  negociacao: 'amarelo',
  ganha: 'verde',
  perdida: 'vermelho',
  rascunho: 'cinza',
  enviada: 'azul',
  aceita: 'verde',
  recusada: 'vermelho',
  expirada: 'amarelo',
  substituida: 'cinza',
  planejado: 'cinza',
  em_execucao: 'azul',
  concluido: 'verde',
  faturado: 'verde',
  cancelado: 'cinza',
  aberta: 'cinza',
  agendada: 'azul',
  em_campo: 'amarelo',
  concluida: 'verde',
  cancelada: 'cinza',
  aberto: 'azul',
  vencido: 'vermelho',
  pago: 'verde',
  novo: 'cinza',
  pesquisando: 'azul',
  pesquisado: 'amarelo',
  mensagens: 'azul',
  aprovado: 'azul',
  contatado: 'amarelo',
  convertido: 'verde',
  descartado: 'cinza',
  ativa: 'azul',
  pausada: 'amarelo',
  ativo: 'azul',
  suspenso: 'amarelo',
  encerrado: 'verde',
  feita: 'verde',
  dispensada: 'cinza',
};

export function tom(status: string | null | undefined): Tom {
  return (status && TONS[status]) || 'cinza';
}

/** Nome de exibição de empresa. */
export function nomeEmpresa(e: { nome_fantasia?: string | null; razao_social: string }): string {
  return e.nome_fantasia || e.razao_social;
}

export const ETAPAS_LEAD: Record<EtapaLead, string> = {
  novo: 'Na fila',
  pesquisando: 'Pesquisando',
  pesquisado: 'Pesquisado',
  mensagens: 'Mensagens prontas',
  aprovado: 'Aprovado',
  contatado: 'Contatado',
  convertido: 'Convertido',
  descartado: 'Descartado',
};

export const STATUS_CAMPANHA: Record<StatusCampanha, string> = {
  ativa: 'Ativa',
  pausada: 'Pausada',
  concluida: 'Concluída',
};

export const CANAIS: Record<Canal, string> = {
  whatsapp: 'WhatsApp',
  email: 'E-mail',
  ligacao: 'Ligação',
  visita: 'Visita',
};

export const TONS_CAMPANHA: Record<TomCampanha, string> = {
  consultivo: 'Consultivo',
  direto: 'Direto',
  formal: 'Formal',
  amigavel: 'Amigável',
};

export const PORTES: Record<string, string> = {
  '01': 'Microempresa',
  '03': 'Pequeno porte',
  '05': 'Demais (médias e grandes)',
};

export const UFS = ['AC', 'AL', 'AP', 'AM', 'BA', 'CE', 'DF', 'ES', 'GO', 'MA', 'MT', 'MS', 'MG', 'PA', 'PB', 'PR', 'PE', 'PI', 'RJ', 'RN', 'RS', 'RO', 'RR', 'SC', 'SP', 'SE', 'TO'];

/** Bytes → "1,2 GB". */
export function tamanho(b: number | null | undefined): string {
  const n = Number(b ?? 0);
  if (n >= 1024 ** 3) return `${(n / 1024 ** 3).toLocaleString('pt-BR', { maximumFractionDigits: 1 })} GB`;
  if (n >= 1024 ** 2) return `${Math.round(n / 1024 ** 2).toLocaleString('pt-BR')} MB`;
  return `${Math.round(n / 1024).toLocaleString('pt-BR')} KB`;
}

export function inteiro(n: number | null | undefined): string {
  return Number(n ?? 0).toLocaleString('pt-BR');
}

/** "4120400" → "4120-4/00". */
export function cnae(c: number | string | null | undefined): string {
  if (c === null || c === undefined || c === '') return '';
  const s = String(c).padStart(7, '0');
  return `${s.slice(0, 4)}-${s.slice(4, 5)}/${s.slice(5)}`;
}

/** Cor da nota de aderência. */
export function tomNota(n: number | null | undefined, minima = 50): Tom {
  if (n === null || n === undefined) return 'cinza';
  if (n >= 75) return 'verde';
  if (n >= minima) return 'azul';
  if (n >= 30) return 'amarelo';
  return 'vermelho';
}

/** Segundos → "3 min" / "1 h 20 min". */
export function duracao(s: number | null | undefined): string {
  const n = Math.round(Number(s ?? 0));
  if (n < 60) return `${n} s`;
  const m = Math.round(n / 60);
  if (m < 60) return `${m} min`;
  return `${Math.floor(m / 60)} h ${m % 60} min`;
}

/** Prioridade da tarefa (1 urgente, 2 normal, 3 baixa). */
export const PRIORIDADES: Record<string, string> = { '1': 'Urgente', '2': 'Normal', '3': 'Baixa' };

/** Percentual com vírgula: 12.5 → "12,5%". */
export function pct(n: number | string | null | undefined, casas = 1): string {
  if (n === null || n === undefined || n === '') return '—';
  return `${Number(n).toLocaleString('pt-BR', { maximumFractionDigits: casas })}%`;
}

/** "2026-10" → "outubro de 2026". */
export function mesExtenso(m: string): string {
  const [a, mm] = m.split('-').map(Number);
  return new Date(a, mm - 1, 1).toLocaleDateString('pt-BR', { month: 'long', year: 'numeric' });
}

export function mesAtual(): string {
  return hojeISO().slice(0, 7);
}

export const CLASSES_RESPOSTA: Record<Classificacao, string> = {
  interessado: 'Interessado',
  retornar: 'Pediu retorno depois',
  sem_interesse: 'Sem interesse',
  sair: 'Pediu para sair',
  auto_resposta: 'Resposta automática',
  outro: 'Outro assunto',
};

export const ESTADOS_ENVIO: Record<string, string> = {
  fila: 'Na fila',
  enviado: 'Enviado',
  erro: 'Erro',
  cancelado: 'Cancelado',
};

export const SITUACAO_CORREIO: Record<string, string> = {
  iniciando: 'Iniciando…',
  desligado: 'Desligado',
  aguardando: 'Aguardando o próximo envio',
  fora_do_horario: 'Fora do horário de envio',
  pausado: 'Pausado (login recusado)',
  enviando: 'Enviando',
  lendo: 'Lendo respostas',
};

/** Tarefas que têm mensagem pronta. */
export const TAREFAS_COM_MENSAGEM = [
  'followup_proposta', 'proposta_vencida', 'cobranca', 'renovacao', 'proximo_servico', 'pedir_indicacao',
  'followup_lead', 'retorno_lead', 'lead_interessado', 'responder_procura', 'responder_email', 'proxima_atividade',
  'responder_entrada', 'agradecer_parceiro', 'inicio_venda',
];

/** Número para wa.me: só dígitos, com 55 na frente. */
export function numeroWhatsapp(t: string | null | undefined): string | null {
  const d = soDigitos(t);
  if (d.length === 10 || d.length === 11) return '55' + d;
  if ((d.length === 12 || d.length === 13) && d.startsWith('55')) return d;
  return null;
}

/** Texto para URL (WhatsApp, mailto). */
export function codificarUrl(s: string): string {
  return encodeURIComponent(s);
}

// ---------------------------------------------------------------- validação dos contatos

export const SITUACAO_VALIDACAO: Record<string, string> = {
  pendente: 'Contatos não validados',
  confirmado: 'Contato confirmado',
  divergente: 'Contato novo achado',
  sem_confirmacao: 'Contato sem confirmação',
  problema: 'Sem contato bom',
  fechada: 'Empresa fechada',
};

export const TOM_VALIDACAO: Record<string, Tom> = {
  pendente: 'cinza',
  confirmado: 'verde',
  divergente: 'azul',
  sem_confirmacao: 'amarelo',
  problema: 'vermelho',
  fechada: 'vermelho',
};

export const STATUS_CONTATO: Record<string, string> = {
  confirmado: 'Confirmado',
  encontrado: 'Achado fora da Receita',
  so_receita: 'Só na Receita',
  suspeito_contador: 'Provável contador',
  invalido: 'Inválido',
  confirmado_engenheiro: 'Confirmado por você',
  errado_engenheiro: 'Errado (você)',
};

export const TOM_CONTATO: Record<string, Tom> = {
  confirmado: 'verde',
  encontrado: 'azul',
  so_receita: 'amarelo',
  suspeito_contador: 'vermelho',
  invalido: 'vermelho',
  confirmado_engenheiro: 'verde',
  errado_engenheiro: 'cinza',
};

export const FONTES_CONTATO: Record<string, string> = {
  receita: 'Receita',
  site: 'site',
  busca: 'outro site',
  rede_social: 'rede social',
  maps: 'Google Maps',
  diretorio: 'site de CNPJ',
  dominio: 'domínio do site',
  pesquisa: 'pesquisa',
  engenheiro: 'você',
};

/** 4120-4/00 */
export function formatarCnae(c: number | null | undefined): string {
  if (c === null || c === undefined) return '';
  const s = String(c).padStart(7, '0');
  return `${s.slice(0, 4)}-${s.slice(4, 5)}/${s.slice(5)}`;
}

// ---------------------------------------------------------------- contratos e obrigações

