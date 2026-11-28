// "Precisa de você" (ERP 1.4, ADR 0049): o que pede uma ação hoje, juntado dos painéis que já
// existem (projetos, documentos, OS, contratos, inspeções dos equipamentos, o Eng CRM e, com o
// complemento, o Financeiro). A tela
// Hoje mostra a lista inteira; o sininho da barra do topo, a contagem e as primeiras.
// Só leitura: cada linha leva à tela onde a coisa se resolve.

import { chamar } from './api';
import { chamarCru } from '$lib/canal';
import { data as dataBr, moeda } from '$lib/formato';
import type { Painel, PainelDocumentos, PainelInspecoes, PainelOs, PainelProjetos } from './gerado/api';
import { ordenar, plural, type Pendencia } from '$lib/pendencias';

// o formato da pendência e a ordem são comuns aos dois programas (2.43)
export type { Gravidade, Pendencia } from '$lib/pendencias';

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
  /** As inspeções dos equipamentos em obra (fase 8, F8-R03): atrasadas e as que vencem dentro do aviso. */
  inspecoes: PainelInspecoes;
  /** O que o Eng CRM mandou e espera alguém (null: integração desligada). */
  doCrm: number | null;
  /** O resumo do Financeiro (null: complemento desligado). */
  financeiro: FinPainel | null;
}

/** Carrega os painéis (o do CRM e o do Financeiro, só se estiverem ligados). */
export async function carregarHoje(): Promise<DadosHoje> {
  const [contratos, os, documentos, projetos, inspecoes, crm, comp] = await Promise.all([
    chamar('contrato_painel'),
    chamar('os_painel'),
    chamar('documento_painel'),
    chamar('projeto_painel'),
    chamar('inspecao_painel'),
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
  return { contratos, os, documentos, projetos, inspecoes, doCrm: crm.conexao.ligada ? crm.pendentes : null, financeiro };
}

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
  // F8-R03: a inspeção atrasada é perigo; a que vence dentro do aviso (7 dias por padrão), alerta
  for (const e of [...d.inspecoes.atrasadas, ...d.inspecoes.proximas]) {
    const atrasada = e.situacao === 'atrasada';
    add({ chave: `insp-${e.id}`, gravidade: atrasada ? 'perigo' : 'alerta',
      titulo: `${atrasada ? 'Inspeção atrasada' : 'Inspeção vence'}: ${e.identificacao}`,
      detalhe: `${e.obra_nome ?? ''}${e.construtora ? ` · ${e.construtora}` : ''} · ${e.parceiro_nome}${e.proxima ? ` · ${atrasada ? 'desde' : 'até'} ${dataBr(e.proxima)}` : ''}`,
      acao: 'Abrir', caminho: `/equipamentos/${e.id}` });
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
  // F9-R02: as obras com equipamento que pararam, acabaram ou não estão no Cadastro Nacional de Obras
  for (const o of d.inspecoes.obras_no_cno ?? []) {
    add({ chave: `cno-${o.obra_id}`, gravidade: 'alerta', titulo: `Obra ${o.nome}: ${o.situacao.toLowerCase().startsWith('não') ? o.situacao.toLowerCase() : `${o.situacao.toLowerCase()} no CNO`}`, detalhe: `${o.equipamentos} equipamento(s) nela${o.desde ? ` · desde ${o.desde.split('-').reverse().join('/')}` : ''}`, acao: 'Ver a obra', caminho: `/obras/${o.obra_id}` });
  }
  // F8-R13: o que o Eng Campo mandou e espera a importação
  const doCelular = d.inspecoes.vindos_do_celular;
  if (doCelular) add({ chave: 'celular', gravidade: 'alerta', titulo: `${doCelular === 1 ? 'Chegou 1 mudança' : `Chegaram ${doCelular} mudanças`} do Eng Campo`, detalhe: 'obras, equipamentos e inspeções feitos no celular, para importar', acao: 'Ver', caminho: '/equipamentos/do-celular' });
  if (d.doCrm) add({ chave: 'crm', gravidade: 'alerta', titulo: `${d.doCrm === 1 ? 'Chegou 1 pedido' : `Chegaram ${d.doCrm} pedidos`} do Eng CRM`, detalhe: 'vendas fechadas e pedidos de orçamento', acao: 'Ver', caminho: '/crm' });
  if (d.os.hoje) add({ chave: 'os-hoje', gravidade: 'normal', titulo: `${plural(d.os.hoje, 'OS para hoje', 'OS para hoje')}`, detalhe: `${d.os.proximos_7} nos próximos 7 dias`, acao: 'Agenda', caminho: '/os' });
  if (d.contratos.a_renovar || d.contratos.a_reajustar) add({ chave: 'contratos', gravidade: 'alerta', titulo: [d.contratos.a_renovar ? plural(d.contratos.a_renovar, 'contrato a renovar', 'contratos a renovar') : '', d.contratos.a_reajustar ? plural(d.contratos.a_reajustar, 'reajuste', 'reajustes') : ''].filter(Boolean).join(' · '), detalhe: 'avisos dos contratos ativos', acao: 'Ver', caminho: '/contratos' });
  if (d.os.a_faturar) add({ chave: 'faturar', gravidade: 'normal', titulo: `${plural(d.os.a_faturar, 'OS concluída', 'OS concluídas')} a faturar: ${moeda(d.os.a_faturar_valor)}`, detalhe: 'fora de contrato', acao: 'Ver', caminho: '/os' });
  return ordenar(l);
}
