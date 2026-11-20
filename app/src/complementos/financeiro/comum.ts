// O que as telas do Financeiro dividem: rótulos e cores de status, formas de pagamento e os grupos
// do plano de contas; e o saldo de um título.

import type { Tom } from '$lib/formato';
import type { Titulo } from './gerado/api';

/** Rótulo e cor de cada status do título. */
export const STATUS: Record<string, [string, Tom]> = {
  aberto: ['aberto', 'azul'],
  parcial: ['parcial', 'amarelo'],
  pago: ['pago', 'verde'],
  cancelado: ['cancelado', 'cinza'],
};

/** As formas de pagamento. */
export const FORMAS: [string, string][] = [
  ['pix', 'PIX'],
  ['boleto', 'Boleto'],
  ['transferencia', 'Transferência'],
  ['dinheiro', 'Dinheiro'],
  ['cartao', 'Cartão'],
  ['cheque', 'Cheque'],
  ['outro', 'Outro'],
];

/** As linhas do DRE (grupos do plano de contas). */
export const GRUPOS: Record<string, string> = {
  receita_servicos: 'Receita de serviços',
  outras_receitas: 'Outras receitas',
  impostos: 'Impostos sobre a nota',
  custo_servicos: 'Custo dos serviços',
  despesas_operacionais: 'Despesas operacionais',
  despesas_financeiras: 'Despesas financeiras',
  investimentos: 'Investimentos',
  retiradas: 'Retiradas',
};

/** O que falta de um título (valor − retenções − o que já foi quitado; nunca negativo). */
export function saldo(t: Pick<Titulo, 'valor' | 'retencoes' | 'quitado' | 'status'>): number {
  if (t.status === 'cancelado') return 0;
  return Math.max(0, Math.round((Number(t.valor) - Number(t.retencoes) - Number(t.quitado)) * 100) / 100);
}

/** O mês "2026-11" no formato do comando ("2026-11-01"). */
export function diaUm(mes: string): string {
  return `${mes}-01`;
}

/** O mês passado ("2026-10" em novembro). */
export function mesPassado(hoje = new Date()): string {
  const d = new Date(hoje.getFullYear(), hoje.getMonth() - 1, 1);
  return `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}`;
}

/** "11,20 %" (o percentual das tabelas fiscais, até 4 casas). */
export function percentual(v: string | number | null | undefined): string {
  if (v === null || v === undefined || v === '') return '—';
  return `${Number(v).toLocaleString('pt-BR', { minimumFractionDigits: 2, maximumFractionDigits: 4 })} %`;
}

/** O arquivo escolhido em base64 (sem o prefixo `data:`), para mandar ao complemento. */
export function base64(arquivo: Blob): Promise<string> {
  return new Promise((ok, falha) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result).split(',', 2)[1] ?? '');
    r.onerror = () => falha(r.error);
    r.readAsDataURL(arquivo);
  });
}

/** O link do WhatsApp com a mensagem pronta (sem número: o WhatsApp pede o contato). */
export function linkWhatsapp(texto: string): string {
  return `https://wa.me/?text=${encodeURIComponent(texto)}`;
}

/** O link de e-mail com o assunto e o texto prontos. */
export function linkEmail(assunto: string, texto: string): string {
  return `mailto:?subject=${encodeURIComponent(assunto)}&body=${encodeURIComponent(texto)}`;
}

/** As retenções que o título pode ter. */
export const RETENCOES: [string, string][] = [
  ['iss', 'ISS'],
  ['inss', 'INSS'],
  ['irrf', 'IR'],
  ['pcc', 'PIS/COFINS/CSLL'],
];

// ---------------------------------------------------------------- as abas (Financeiro 1.4, F3-R11)

/** Uma aba (o id e o rótulo). */
export type Aba = { id: string; rotulo: string };

/**
 * As abas do Financeiro: seis (Resumo, A receber, A pagar, Conciliação, Cobrança e Relatórios). A aba
 * Cadastros só aparece com o ERP antigo, que não tem as contas e o plano de contas nas Configurações
 * dele (`configuracoes` vem no contexto do ERP 1.5 em diante, F3-R12).
 */
export function abasDoFinanceiro(configuracoes: boolean): Aba[] {
  const l: Aba[] = [
    { id: 'resumo', rotulo: 'Resumo' }, { id: 'receber', rotulo: 'A receber' }, { id: 'pagar', rotulo: 'A pagar' },
    { id: 'conciliacao', rotulo: 'Conciliação' }, { id: 'cobranca', rotulo: 'Cobrança' }, { id: 'relatorios', rotulo: 'Relatórios' },
  ];
  return configuracoes ? l : [...l, { id: 'cadastros', rotulo: 'Cadastros' }];
}

/** As abas de dentro: A pagar (as contas e as despesas fixas), Relatórios e Cadastros. */
export const DENTRO: Record<string, Aba[]> = {
  pagar: [{ id: 'titulos', rotulo: 'Contas a pagar' }, { id: 'fixas', rotulo: 'Despesas fixas' }],
  relatorios: [{ id: 'impostos', rotulo: 'Impostos' }, { id: 'dre', rotulo: 'DRE' }, { id: 'contador', rotulo: 'Contador' }],
  cadastros: [{ id: 'contas', rotulo: 'Contas e caixa' }, { id: 'categorias', rotulo: 'Plano de contas' }],
};

/**
 * Onde abre um nome de tela (os botões do Resumo e da Conciliação pedem `contas`, `fixas`, `dre`…):
 * a aba e a aba de dentro; `null` quando ela mora nas Configurações do ERP (contas e plano de contas).
 */
export function destinoDe(nome: string, configuracoes: boolean): [string, string] | null {
  for (const [aba, dentro] of Object.entries(DENTRO)) {
    if (dentro.some((d) => d.id === nome)) return aba === 'cadastros' && configuracoes ? null : [aba, nome];
  }
  return [nome, ''];
}
