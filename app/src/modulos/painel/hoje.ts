// "Precisa de você" do Eng CRM (2.43, F4-R01, docs/acabamento/fase-4.md), no molde de `erp/hoje.ts`:
// uma lista só, a mais urgente no alto, juntada dos painéis que já existem (o Hoje, as Entradas, a
// Carteira e as propostas). A tela Hoje mostra a lista inteira; o sininho, a contagem e as primeiras.
// Só leitura: cada linha leva à tela onde a coisa se resolve (a lista já filtrada, quando há filtro).

import { chamar } from '$lib/api';
import { moeda, relativo } from '$lib/formato';
import { ordenar, plural, type Pendencia } from '$lib/pendencias';
import type { PainelCarteira, PainelEntradas, PainelHoje, Proposta } from '$lib/tipos';

/** Dias sem resposta para uma proposta enviada entrar na lista. */
export const DIAS_PROPOSTA_SEM_RETORNO = 7;

/** Tudo o que a lista usa, carregado de uma vez. */
export interface DadosHojeCrm {
  hoje: PainelHoje;
  entradas: PainelEntradas;
  carteira: PainelCarteira;
  /** as propostas enviadas (a lista separa as sem retorno) */
  enviadas: Proposta[];
}

/** Carrega os painéis do CRM. */
export async function carregarHojeCrm(): Promise<DadosHojeCrm> {
  const [hoje, entradas, carteira, enviadas] = await Promise.all([
    chamar('painel_hoje'),
    chamar('entrada_painel', { dias: 30 }),
    chamar('carteira_painel', { dias: 90 }),
    chamar('proposta_listar', { filtro: { status: 'enviada' } }),
  ]);
  return { hoje, entradas, carteira, enviadas };
}

/** Quantos dias entre duas datas ISO (só a parte do dia). */
function diasEntre(de: string, ate: string): number {
  return Math.round((Date.parse(ate.slice(0, 10)) - Date.parse(de.slice(0, 10))) / 86_400_000);
}

/** As propostas enviadas há `DIAS_PROPOSTA_SEM_RETORNO` dias ou mais, sem resposta. */
export function propostasSemRetorno(d: DadosHojeCrm): Proposta[] {
  return d.enviadas.filter((p) => p.enviada_em && !p.respondida_em && diasEntre(p.enviada_em, d.hoje.hoje) >= DIAS_PROPOSTA_SEM_RETORNO);
}

/** As pendências na ordem: passou do prazo, vence logo, para saber. */
export function pendenciasCrm(d: DadosHojeCrm): Pendencia[] {
  const l: Pendencia[] = [];
  const add = (p: Pendencia) => l.push(p);
  const h = d.hoje;
  // retornos vencidos: cada oportunidade é uma linha (é a lista que mais pede ação)
  for (const o of h.followups) {
    add({ chave: `ret-${o.id}`, gravidade: 'perigo', titulo: `Retorno ${relativo(o.proxima_atividade_em)}: ${o.titulo}`, detalhe: `${o.empresa_nome ?? ''} · ${moeda(o.valor_estimado)}`, acao: 'Abrir', caminho: `/oportunidades/${o.id}` });
  }
  if (h.agenda.atrasadas.length) {
    add({ chave: 'tarefas-atrasadas', gravidade: 'perigo', titulo: plural(h.agenda.atrasadas.length, 'tarefa atrasada', 'tarefas atrasadas'), detalhe: h.agenda.atrasadas.slice(0, 2).map((t) => t.titulo).join(' · '), acao: 'Agenda', caminho: '/agenda' });
  }
  if (d.entradas.sem_resposta) {
    add({ chave: 'entradas', gravidade: d.entradas.atrasados ? 'perigo' : 'alerta', titulo: plural(d.entradas.sem_resposta, 'contato sem resposta', 'contatos sem resposta'), detalhe: d.entradas.atrasados ? `${d.entradas.atrasados} há mais de 2 horas` : 'chegaram pelas Entradas', acao: 'Responder', caminho: '/entradas?situacao=nova' });
  }
  if (d.carteira.resumo.vencidos) {
    add({ chave: 'carteira-vencidos', gravidade: 'perigo', titulo: `${plural(d.carteira.resumo.vencidos, 'serviço vencido', 'serviços vencidos')} sem renovar`, detalhe: `${moeda(d.carteira.resumo.valor_vencidos)} na carteira`, acao: 'Renovar', caminho: '/carteira?visao=vencidos' });
  }
  for (const p of propostasSemRetorno(d)) {
    add({ chave: `prop-${p.id}`, gravidade: 'alerta', titulo: `Proposta sem retorno: ${p.codigo}`, detalhe: `${p.empresa_nome ?? ''} · enviada ${relativo(p.enviada_em)}`, acao: 'Cobrar', caminho: `/propostas/${p.id}` });
  }
  for (const o of h.sem_followup) {
    add({ chave: `semret-${o.id}`, gravidade: 'alerta', titulo: `Sem próximo passo: ${o.titulo}`, detalhe: o.empresa_nome ?? '', acao: 'Marcar', caminho: `/oportunidades/${o.id}` });
  }
  if (h.emails_pendentes.length) {
    add({ chave: 'emails', gravidade: 'alerta', titulo: plural(h.emails_pendentes.length, 'resposta de e-mail para conferir', 'respostas de e-mail para conferir'), detalhe: h.emails_pendentes.slice(0, 2).map((m) => m.nome_de ?? m.de).join(' · '), acao: 'Conferir', caminho: '/email' });
  }
  // F9-R04: as obras novas do Cadastro Nacional de Obras (prospectar a construtora)
  if (h.obras_cno_novas) {
    add({ chave: 'obras-cno', gravidade: 'normal', titulo: plural(h.obras_cno_novas, 'obra nova no CNO', 'obras novas no CNO'), detalhe: 'das cidades escolhidas, com a construtora', acao: 'Ver', caminho: '/obras-cno' });
  }
  if (d.carteira.resumo.vencendo) {
    add({ chave: 'carteira-vencendo', gravidade: 'normal', titulo: `${plural(d.carteira.resumo.vencendo, 'renovação', 'renovações')} em 90 dias`, detalhe: `${moeda(d.carteira.resumo.valor_vencendo)} na carteira`, acao: 'Ver', caminho: '/carteira?visao=vencendo' });
  }
  if (h.agenda.de_hoje.length) {
    add({ chave: 'tarefas-hoje', gravidade: 'normal', titulo: plural(h.agenda.de_hoje.length, 'tarefa para hoje', 'tarefas para hoje'), detalhe: h.agenda.de_hoje.slice(0, 2).map((t) => t.titulo).join(' · '), acao: 'Agenda', caminho: '/agenda' });
  }
  return ordenar(l);
}
