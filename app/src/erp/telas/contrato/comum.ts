// O que as telas do contrato dividem: rótulos de status, tipos, índices, períodos e motivos de fim,
// os itens e parcelas em branco e a divisão de um valor em parcelas iguais.

import type { IndiceReajuste, ItemContrato, MotivoEncerramento, ParcelaPlano, StatusContrato, TipoContrato } from '../../gerado/api';
import type { Tom } from '$lib/formato';

/** Rótulo e cor de cada status. */
export const STATUS: Record<StatusContrato, [string, Tom]> = {
  rascunho: ['rascunho', 'cinza'],
  ativo: ['ativo', 'verde'],
  encerrado: ['encerrado', 'azul'],
  cancelado: ['cancelado', 'vermelho'],
};

/** Avulso ou recorrente, como a tela fala. */
export const TIPOS: Record<TipoContrato, string> = {
  avulso: 'Avulso (um serviço, com começo e fim)',
  recorrente: 'Recorrente (valor por período: PMOC, manutenção, RT)',
};

/** As mudanças do contrato ativo que têm formulário próprio. */
export type TipoMudanca = 'aditivo' | 'reajuste' | 'renovacao';

/** Os índices do reajuste anual. */
export const INDICES: Record<IndiceReajuste, string> = {
  ipca: 'IPCA (IBGE)',
  igpm: 'IGP-M (FGV)',
  incc: 'INCC (FGV)',
  inpc: 'INPC (IBGE)',
  nenhum: 'Sem reajuste',
};

/** Os períodos de cobrança do recorrente (em meses). */
export const PERIODOS: [number, string][] = [
  [1, 'Mensal'],
  [2, 'Bimestral'],
  [3, 'Trimestral'],
  [6, 'Semestral'],
  [12, 'Anual'],
];

/** O nome do período ("por mês", "a cada 3 meses"). */
export function porPeriodo(meses: number): string {
  return meses === 1 ? 'por mês' : `a cada ${meses} meses`;
}

/** Por que o contrato terminou. */
export const MOTIVOS_FIM: Record<MotivoEncerramento, string> = {
  concluido: 'Serviço concluído',
  fim_da_vigencia: 'Fim da vigência, sem renovar',
  pedido_do_cliente: 'O cliente pediu',
  inadimplencia: 'O cliente não pagou',
  outro: 'Outro motivo',
};

/** Onde o cliente consulta o índice acumulado (a Calculadora do Cidadão, do Banco Central). */
export const CALCULADORA_BC = 'https://www3.bcb.gov.br/CALCIDADAO/publico/corrigirPorIndice.do?method=corrigirPorIndice';

/** Um item do escopo em branco. */
export function itemVazio(): ItemContrato {
  return {
    servico_id: null, descricao: '', detalhe: null, quantidade: '1', unidade: 'un', preco_unitario: null,
    exige_art: false, documentos: [], recorrente: false, periodicidade_meses: null,
  };
}

/** Uma parcela combinada em branco. */
export function parcelaVazia(): ParcelaPlano {
  return { descricao: '', valor: '0', vencimento: null };
}

/** Soma `meses` meses a uma data ISO (o dia que não existe vira o último do mês). */
export function somarMeses(iso: string, meses: number): string {
  const [a, m, d] = iso.split('-').map(Number);
  const alvo = new Date(Date.UTC(a, m - 1 + meses, 1));
  const ultimo = new Date(Date.UTC(alvo.getUTCFullYear(), alvo.getUTCMonth() + 1, 0)).getUTCDate();
  alvo.setUTCDate(Math.min(d, ultimo));
  return alvo.toISOString().slice(0, 10);
}

/**
 * Divide `total` em `n` parcelas iguais, uma por mês a partir de `primeiro` (ISO); os centavos que
 * sobram vão na primeira. Ex.: 1.000 em 3 → 333,34 + 333,33 + 333,33.
 */
export function dividir(total: number, n: number, primeiro: string | null): ParcelaPlano[] {
  const centavos = Math.round(total * 100);
  const base = Math.floor(centavos / n);
  return Array.from({ length: n }, (_, i) => ({
    descricao: n === 1 ? 'Parcela única' : `Parcela ${i + 1} de ${n}`,
    valor: ((i === 0 ? base + (centavos - base * n) : base) / 100).toFixed(2),
    vencimento: primeiro ? somarMeses(primeiro, i) : null,
  }));
}
