// Rótulos da proposta técnica-comercial (2.9) e dos aditivos.
export const CANAIS_DEMANDA: Record<string, string> = {
  whatsapp: 'WhatsApp',
  visita: 'Visita',
  reuniao: 'Reunião',
  ligacao: 'Ligação',
  email: 'E-mail',
  indicacao: 'Indicação',
  outro: 'Outro',
};

export const CANAIS_ACEITE: Record<string, string> = {
  whatsapp: 'WhatsApp',
  email: 'E-mail',
  verbal: 'De boca (reunião ou telefone)',
  assinatura: 'Assinou a proposta',
  pedido_compra: 'Pedido de compra',
  contrato: 'Contrato',
  outro: 'Outro',
};

export const MOTIVOS_REVISAO: Record<string, string> = {
  desconto: 'Pedido de desconto',
  escopo: 'Mudança de escopo',
  prazo: 'Mudança de prazo',
  pagamento: 'Forma de pagamento',
  correcao: 'Correção',
  outro: 'Outro',
};

export const TIPOS_ADITIVO: Record<string, string> = {
  acrescimo: 'Acréscimo de escopo',
  supressao: 'Supressão de escopo',
  prazo: 'Alteração de prazo',
  reajuste: 'Reajuste de valor',
};

export const STATUS_ADITIVO: Record<string, string> = {
  rascunho: 'Rascunho',
  enviado: 'Enviado',
  aprovado: 'Aprovado',
  recusado: 'Recusado',
};

/** Valor de cada parcela (mesma regra do núcleo: % do total; a última leva o arredondamento). */
export function valoresParcelas(parcelas: { percentual: unknown; valor: unknown }[], total: number): number[] {
  const v = parcelas.map((p) => (p.valor != null && p.valor !== '' ? Number(p.valor) : p.percentual != null && p.percentual !== '' ? Math.round(total * Number(p.percentual)) / 100 : 0));
  const todasPct = parcelas.length > 0 && parcelas.every((p) => p.percentual != null && p.percentual !== '' && (p.valor == null || p.valor === ''));
  const soma = parcelas.reduce((s, p) => s + Number(p.percentual ?? 0), 0);
  if (todasPct && Math.abs(soma - 100) < 1e-9) {
    const resto = Math.round((total - v.reduce((a, b) => a + b, 0)) * 100) / 100;
    v[v.length - 1] = Math.round((v[v.length - 1] + resto) * 100) / 100;
  }
  return v;
}
