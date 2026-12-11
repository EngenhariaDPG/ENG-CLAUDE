// O relatório em PDF feito no celular (fase 8, F8-R06): junta a inspeção da fila e a cópia dos dados do
// ERP no formato que o lado nativo (Rust, `eng-erp-inspecao-base::pdf`) desenha. O PDF sai igual ao que
// o ERP gera na sincronia. As fotos vão como endereço `data:` (o Rust decodifica).
// Fase 11 (F11-R05): com o modelo do tipo, o PDF sai pelos blocos dele, com os dados pela chave, as imagens (o logo
// do cliente e as da biblioteca) e as assinaturas.
// Fase 16 (F16-R02): o laudo técnico sai do mesmo jeito (`montarLaudo`): o relatório da inspeção com a conclusão, o
// número do laudo (o provisório, até o ERP numerar), a norma do modelo e o desenho do laudo.

import type { ConclusaoLaudo, DadosLaudo, EquipamentoNoCampo, ItemRespondido, LayoutRelatorio, Resposta, Responsavel } from '../erp/gerado/api';
import { CONCLUSAO } from '../erp/telas/equipamentos/comum';
import { textoDaPendencia, valorParaLer } from '../erp/ui/inspecao/formato';
import { data as dataBr } from '$lib/formato';
import { ler } from './armazem';
import { campo, equipamento, type NaFila } from './nucleo.svelte';

/** Uma pendência no relatório. */
export interface PendenciaDoRelatorio {
  texto: string;
  aberta_em: string | null;
  observacao: string | null;
  fotos: string[];
  /** F18-R01: quem resolve */
  responsavel: Responsavel;
}

/** O que o lado nativo recebe para desenhar o PDF (o espelho de `DadosRelatorio`). */
export interface RelatorioCampo {
  titulo: string;
  rodape: string | null;
  logo: string | null;
  empresa: string;
  ficha: [string, string][];
  itens: { texto: string; resposta: Resposta; secao: string | null; referencia: string | null; valor: string | null; observacao: string | null; fotos: string[]; responsavel: Responsavel }[];
  novas: PendenciaDoRelatorio[];
  corrigidas: PendenciaDoRelatorio[];
  continuam: PendenciaDoRelatorio[];
  observacoes: string | null;
  /** F11-R03: os blocos do modelo (vazio = o relatório de sempre) */
  layout: LayoutRelatorio | null;
  /** os dados pela chave (o bloco de dados e as variáveis `{chave}`) */
  valores: { chave: string; rotulo: string; valor: string }[];
  /** as imagens pela origem ("logo_cliente", "biblioteca:ID"), em endereço `data:` */
  imagens: [string, string][];
  /** as assinaturas, com o desenho em endereço `data:` */
  assinaturas: { papel: string; nome: string; cargo: string | null; imagem: string }[];
  /** F16-R02: a conclusão do laudo (com ela, o PDF é o laudo técnico) */
  conclusao?: { situacao: ConclusaoLaudo; parecer: string; recomendacoes: string[] } | null;
  /** F18-R03: o nome do dono do equipamento, nos títulos das pendências */
  dono?: string | null;
  /** F18-R04: o relatório da obra só com a parte dela */
  so_da_obra?: boolean;
}

/** As fotos guardadas no aparelho, como `data:` (a que sumiu fica de fora). */
async function fotos(lista: { sha256: string }[]): Promise<string[]> {
  const saida: string[] = [];
  for (const f of lista) {
    const c = await ler<string>('fotos', f.sha256);
    if (c) saida.push(c);
  }
  return saida;
}

/** As linhas da ficha: a inspeção, a locadora, a obra, o equipamento e o RT (como no ERP). */
function ficha(e: EquipamentoNoCampo, data: string, codigo: string | null): [string, string][] {
  const d = campo.dados!;
  const linhas: [string, string][] = [
    ['Inspeção', codigo ? `${codigo} · ${dataBr(data)}` : `${dataBr(data)} (a enviar ao ERP)`],
    ['Locadora', e.resumo.parceiro_nome],
    ['Obra', e.obra?.nome ?? 'Fora de obra'],
  ];
  const mais = (rotulo: string, valor: string | null | undefined) => valor && linhas.push([rotulo, valor]);
  const o = e.obra;
  mais('Endereço da obra', [o?.endereco, o?.cidade && `${o.cidade}${o.uf ? `/${o.uf}` : ''}`].filter(Boolean).join(' — '));
  mais('Construtora', o?.construtora);
  mais('Equipamento', `${e.dados.identificacao} · ${e.resumo.codigo} · ${e.tipo.nome}`);
  mais('Fabricante e modelo', [e.dados.fabricante, e.dados.modelo].filter(Boolean).join(' '));
  mais('Número de série', e.dados.numero_serie);
  mais('Capacidade', e.dados.capacidade);
  for (const c of e.tipo.campos) mais(c.rotulo, e.dados.campos[c.id]);
  mais('Responsável técnico', [d.rt_nome, d.rt_crea && `CREA ${d.rt_crea}`].filter(Boolean).join(' — '));
  return linhas;
}

/** Os dados pela chave, como o ERP monta (`relatorio_inspecao.rs`); o vazio fica de fora. */
function valores(e: EquipamentoNoCampo, data: string, observacoes: string | null, codigo: string | null) {
  const d = campo.dados!;
  const o = e.obra;
  const pares: [string, string, string | null | undefined][] = [
    ['inspecao', 'Inspeção', codigo ?? 'a enviar ao ERP'],
    ['data', 'Data da inspeção', dataBr(data)],
    ['cliente', 'Cliente', e.resumo.parceiro_nome],
    ['obra', 'Obra', o?.nome],
    ['endereco', 'Endereço da obra', [o?.endereco, o?.cidade && `${o.cidade}${o.uf ? `/${o.uf}` : ''}`].filter(Boolean).join(' — ')],
    ['construtora', 'Construtora', o?.construtora],
    ['equipamento', 'Equipamento', e.dados.identificacao],
    ['codigo', 'Código', e.resumo.codigo],
    ['tipo', 'Tipo', e.tipo.nome],
    ['fabricante', 'Fabricante', e.dados.fabricante],
    ['modelo', 'Modelo', e.dados.modelo],
    ['numero_serie', 'Número de série', e.dados.numero_serie],
    ['capacidade', 'Capacidade', e.dados.capacidade],
    ['inspetor', 'Responsável técnico', d.rt_nome],
    ['crea', 'CREA', d.rt_crea],
    ['observacoes', 'Observações', observacoes],
    ...e.tipo.campos.map((c): [string, string, string | undefined] => [`campo:${c.id}`, c.rotulo, e.dados.campos[c.id]]),
  ];
  return pares.filter(([, , v]) => v && String(v).trim()).map(([chave, rotulo, valor]) => ({ chave, rotulo, valor: String(valor) }));
}

/** As imagens que o relatório do modelo usa: o logo do cliente do equipamento e as da biblioteca. */
function imagens(e: EquipamentoNoCampo, layout: LayoutRelatorio | undefined): [string, string][] {
  if (!layout) return [];
  const d = campo.dados!;
  const saida: [string, string][] = [];
  const logo = d.logos_clientes?.find(([id]) => id === e.resumo.parceiro_id);
  if (logo) saida.push(['logo_cliente', logo[1]]);
  for (const [origem, endereco] of d.imagens ?? []) saida.push([origem, endereco]);
  return saida;
}

/**
 * Monta o relatório de uma inspeção da fila. As pendências seguem a regra do ERP (F8-R05). Com o `codigo` (fase 15,
 * F15-R05: a inspeção que já está no ERP), as pendências de antes ficam de fora (as de agora não são as daquele dia)
 * e só saem as fotos que estão no celular.
 */
export async function montarRelatorio(f: Pick<NaFila, 'nova'>, codigo: string | null = null): Promise<RelatorioCampo> {
  const e = equipamento(f.nova.equipamento_id);
  if (!e || !campo.dados) throw new Error('Equipamento fora da cópia do celular');
  const n = f.nova;
  const respostas = new Map(n.pendencias.map((r) => [r.pendencia_id, r]));
  const pend = async (texto: string, aberta: string | null, obs: string | null, fs: { sha256: string }[], responsavel: Responsavel = 'dono') =>
    ({ texto, aberta_em: aberta && dataBr(aberta), observacao: obs, fotos: await fotos(fs), responsavel });
  const [corrigidas, continuam]: PendenciaDoRelatorio[][] = [[], []];
  const deAntes = codigo ? [] : e.pendencias;
  for (const p of deAntes) {
    const r = respostas.get(p.id);
    const item = n.itens.find((i) => i.id === p.item_id && i.resposta === 'nao_conforme');
    const alvo = r?.corrigida ? corrigidas : continuam;
    // F18-R01: a troca desta visita vale já no relatório
    alvo.push(await pend(p.texto, p.aberta_em, r?.observacao ?? item?.observacao ?? null, r?.fotos ?? item?.fotos ?? [], r?.responsavel ?? p.responsavel ?? 'dono'));
  }
  // item não conforme sem pendência aberta que continua abre uma nova
  const continuaItem = new Set(deAntes.filter((p) => !respostas.get(p.id)?.corrigida).map((p) => p.item_id));
  const novas: PendenciaDoRelatorio[] = [];
  for (const i of n.itens.filter((x: ItemRespondido) => x.resposta === 'nao_conforme' && !continuaItem.has(x.id))) {
    novas.push(await pend(i.texto, n.data, i.observacao, i.fotos, i.responsavel ?? 'dono'));
  }
  // F14-R02: as pendências fora do checklist também são novas, com a categoria antes do texto
  for (const p of n.fora_do_checklist ?? []) {
    novas.push(await pend(textoDaPendencia(p), n.data, p.observacao ?? null, p.fotos ?? [], p.responsavel ?? 'dono'));
  }
  const itens = [];
  for (const i of n.itens) {
    itens.push({
      texto: i.texto, resposta: i.resposta, secao: i.secao ?? null, referencia: i.referencia ?? null,
      valor: valorParaLer(i, i.valor), observacao: i.observacao, fotos: await fotos(i.fotos), responsavel: i.responsavel ?? 'dono',
    });
  }
  const a = campo.dados.ajustes;
  const modelo = campo.dados.modelos?.find((m) => m.id === n.modelo_id);
  const assinaturas = [];
  for (const x of n.assinaturas ?? []) {
    const [imagem] = await fotos([x.imagem]);
    if (imagem) assinaturas.push({ papel: x.papel, nome: x.nome, cargo: x.cargo ?? null, imagem });
  }
  return {
    titulo: a.relatorio_titulo, rodape: a.relatorio_rodape, logo: campo.dados.logo, empresa: campo.dados.empresa,
    ficha: ficha(e, n.data, codigo), itens, novas, corrigidas, continuam, observacoes: n.observacoes,
    layout: modelo?.dados.relatorio ?? null, valores: valores(e, n.data, n.observacoes, codigo), imagens: imagens(e, modelo?.dados.relatorio), assinaturas,
    dono: e.resumo.parceiro_nome,
  };
}

/** As pendências abertas depois da inspeção (as novas e as que continuam), pelo texto: a base da sugestão do laudo. */
export const abertasDoRelatorio = (r: RelatorioCampo) => [...r.novas, ...r.continuam].map((p) => p.texto);

/**
 * O laudo técnico da inspeção (F16-R02): o relatório dela com a conclusão, as variáveis do laudo ({laudo},
 * {conclusao}, {norma}) e o desenho do laudo do modelo (sem modelo, o nativo usa o laudo padrão).
 */
export async function montarLaudo(r: RelatorioCampo, modeloId: number | null | undefined, numero: string, d: DadosLaudo): Promise<RelatorioCampo> {
  const modelo = campo.dados?.modelos?.find((m) => m.id === modeloId);
  const extras = [
    { chave: 'laudo', rotulo: 'Laudo', valor: numero },
    { chave: 'conclusao', rotulo: 'Conclusão', valor: CONCLUSAO[d.conclusao][0] },
    { chave: 'norma', rotulo: 'Norma', valor: modelo?.dados.norma ?? '' },
  ].filter((v) => v.valor.trim());
  return {
    ...r,
    layout: modelo?.dados.laudo ?? null,
    valores: [...r.valores, ...extras],
    conclusao: { situacao: d.conclusao, parecer: d.parecer, recomendacoes: d.recomendacoes.filter((x) => x.trim()) },
  };
}
