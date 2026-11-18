// "Precisa de você" (ERP 1.4, ADR 0049): o que pede uma ação hoje, juntado dos painéis que já
// existem (projetos, documentos, OS, contratos, o Eng CRM e, com o complemento, o Financeiro). A tela
// Hoje mostra a lista inteira; o sininho da barra do topo, a contagem e as primeiras.
// Só leitura: cada linha leva à tela onde a coisa se resolve.

import { chamar } from './api';
import { chamarCru } from '$lib/canal';
import { data as dataBr, moeda } from '$lib/formato';
import type { Painel, PainelDocumentos, PainelOs, PainelProjetos } from './gerado/api';

/** Quão urgente: `perigo` (passou do prazo), `alerta` (vence logo), `normal` (para saber). */
export type Gravidade = 'perigo' | 'alerta' | 'normal';

/** Uma linha do "Precisa de você". */
export interface Pendencia {
  /** Chave única (para a lista). */
  chave: string;
  gravidade: Gravidade;
  /** O que é (curto, começa pelo assunto). */
  titulo: string;
  /** De quem / detalhe. */
  detalhe: string;
  /** Rótulo do botão. */
  acao: string;
  /** A tela que resolve. */
  caminho: string;
}

/** O resumo do Financeiro (complemento) que interessa aqui. */
interface FinPainel {
  receber_vencido: string;
  pagar_vencido: string;
  cobrar_hoje: number;
}

/** Tudo o que a tela Hoje usa, carregado de uma vez. */
export interface DadosHoje {
  contratos: Painel;
  os: PainelOs;
  documentos: PainelDocumentos;
  projetos: PainelProjetos;
  /** O que o Eng CRM mandou e espera alguém (null: integração desligada). */
  doCrm: number | null;
  /** O resumo do Financeiro (null: complemento desligado). */
  financeiro: FinPainel | null;
}

/** Carrega os painéis (o do CRM e o do Financeiro, só se estiverem ligados). */
export async function carregarHoje(): Promise<DadosHoje> {
  const [contratos, os, documentos, projetos, crm, comp] = await Promise.all([
    chamar('contrato_painel'),
    chamar('os_painel'),
    chamar('documento_painel'),
    chamar('projeto_painel'),
    chamar('integracao_ver'),
    chamar('complemento_status'),
  ]);
  let financeiro: FinPainel | null = null;
  if (comp.ligado) {
    try {
      // os `fin_*` o ERP repassa ao complemento (ADR 0041); o tipo é do complemento, por isso cru
      financeiro = await chamarCru<FinPainel>('fin_painel', {});
    } catch {
      financeiro = null;
    }
  }
  return { contratos, os, documentos, projetos, doCrm: crm.conexao.ligada ? crm.pendentes : null, financeiro };
}

const plural = (n: number, um: string, varios: string) => `${n} ${n === 1 ? um : varios}`;

/** As pendências na ordem: passou do prazo, vence logo, para saber. */
export function pendencias(d: DadosHoje): Pendencia[] {
  const l: Pendencia[] = [];
  const add = (p: Pendencia) => l.push(p);
  for (const p of d.projetos.atrasados) {
    add({ chave: `prj-${p.id}`, gravidade: 'perigo', titulo: `Projeto atrasado: ${p.dados.titulo}`,
      detalhe: `${p.codigo} · ${p.parceiro_nome}${p.dados.entrega_prevista ? ` · entrega ${dataBr(p.dados.entrega_prevista)}` : ''}`,
      acao: 'Abrir', caminho: `/projetos/${p.id}` });
  }
  for (const e of d.projetos.etapas) {
    add({ chave: `etp-${e.projeto_id}-${e.etapa}-${e.fim}`, gravidade: e.atrasada ? 'perigo' : 'normal',
      titulo: `${e.atrasada ? 'Etapa atrasada' : 'Etapa termina'}: ${e.etapa}`,
      detalhe: `${e.codigo} · ${e.cliente}${e.responsavel ? ` · ${e.responsavel}` : ''} · ${e.atrasada ? 'desde' : 'até'} ${dataBr(e.fim)}`,
      acao: 'Cronograma', caminho: `/projetos/${e.projeto_id}` });
  }
  if (d.os.atrasadas) add({ chave: 'os-atrasadas', gravidade: 'perigo', titulo: `${plural(d.os.atrasadas, 'OS atrasada', 'OS atrasadas')}`, detalhe: 'pendentes com a data passada', acao: 'Ver', caminho: '/os' });
  for (const doc of d.documentos.lista) {
    const vencido = doc.situacao === 'vencido';
    add({ chave: `doc-${doc.id}`, gravidade: vencido ? 'perigo' : 'alerta',
      titulo: `${vencido ? 'Documento vencido' : 'Documento vence'}: ${doc.dados.titulo}`,
      detalhe: `${doc.alvo_nome ?? 'A minha empresa'}${doc.dados.validade ? ` · ${vencido ? 'venceu' : 'vale até'} ${dataBr(doc.dados.validade)}` : ''}`,
      acao: 'Abrir', caminho: `/documentos/${doc.id}` });
  }
  const f = d.financeiro;
  if (f && Number(f.receber_vencido) > 0) add({ chave: 'fin-receber', gravidade: 'perigo', titulo: `A receber vencido: ${moeda(f.receber_vencido)}`, detalhe: f.cobrar_hoje ? `${plural(f.cobrar_hoje, 'cliente para cobrar hoje', 'clientes para cobrar hoje')}` : 'no Financeiro', acao: 'Cobrar', caminho: '/financeiro' });
  else if (!f && d.contratos.vencidas) add({ chave: 'parcelas', gravidade: 'perigo', titulo: `${plural(d.contratos.vencidas, 'parcela vencida', 'parcelas vencidas')}: ${moeda(d.contratos.vencidas_valor)}`, detalhe: 'dos contratos', acao: 'Ver', caminho: '/contratos' });
  if (f && Number(f.pagar_vencido) > 0) add({ chave: 'fin-pagar', gravidade: 'perigo', titulo: `A pagar vencido: ${moeda(f.pagar_vencido)}`, detalhe: 'no Financeiro', acao: 'Pagar', caminho: '/financeiro' });
  if (d.doCrm) add({ chave: 'crm', gravidade: 'alerta', titulo: `${d.doCrm === 1 ? 'Chegou 1 pedido' : `Chegaram ${d.doCrm} pedidos`} do Eng CRM`, detalhe: 'vendas fechadas e pedidos de orçamento', acao: 'Ver', caminho: '/crm' });
  if (d.os.hoje) add({ chave: 'os-hoje', gravidade: 'normal', titulo: `${plural(d.os.hoje, 'OS para hoje', 'OS para hoje')}`, detalhe: `${d.os.proximos_7} nos próximos 7 dias`, acao: 'Agenda', caminho: '/os' });
  if (d.contratos.a_renovar || d.contratos.a_reajustar) add({ chave: 'contratos', gravidade: 'alerta', titulo: [d.contratos.a_renovar ? plural(d.contratos.a_renovar, 'contrato a renovar', 'contratos a renovar') : '', d.contratos.a_reajustar ? plural(d.contratos.a_reajustar, 'reajuste', 'reajustes') : ''].filter(Boolean).join(' · '), detalhe: 'avisos dos contratos ativos', acao: 'Ver', caminho: '/contratos' });
  if (d.os.a_faturar) add({ chave: 'faturar', gravidade: 'normal', titulo: `${plural(d.os.a_faturar, 'OS concluída', 'OS concluídas')} a faturar: ${moeda(d.os.a_faturar_valor)}`, detalhe: 'fora de contrato', acao: 'Ver', caminho: '/os' });
  const ordem: Record<Gravidade, number> = { perigo: 0, alerta: 1, normal: 2 };
  return l.sort((a, b) => ordem[a.gravidade] - ordem[b.gravidade]);
}
