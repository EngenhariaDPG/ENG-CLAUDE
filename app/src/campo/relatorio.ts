// O relatório em PDF feito no celular (fase 8, F8-R06): junta a inspeção da fila e a cópia dos dados do
// ERP no formato que o lado nativo (Rust, `eng-erp-inspecao-base::pdf`) desenha. O PDF sai igual ao que
// o ERP gera na sincronia. As fotos vão como endereço `data:` (o Rust decodifica).

import type { EquipamentoNoCampo, ItemRespondido, Resposta } from '../erp/gerado/api';
import { data as dataBr } from '$lib/formato';
import { ler } from './armazem';
import { campo, equipamento, type NaFila } from './nucleo.svelte';

/** Uma pendência no relatório. */
export interface PendenciaDoRelatorio {
  texto: string;
  aberta_em: string | null;
  observacao: string | null;
  fotos: string[];
}

/** O que o lado nativo recebe para desenhar o PDF (o espelho de `DadosRelatorio`). */
export interface RelatorioCampo {
  titulo: string;
  rodape: string | null;
  logo: string | null;
  empresa: string;
  ficha: [string, string][];
  itens: { texto: string; resposta: Resposta; observacao: string | null; fotos: string[] }[];
  novas: PendenciaDoRelatorio[];
  corrigidas: PendenciaDoRelatorio[];
  continuam: PendenciaDoRelatorio[];
  observacoes: string | null;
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
function ficha(e: EquipamentoNoCampo, data: string): [string, string][] {
  const d = campo.dados!;
  const linhas: [string, string][] = [
    ['Inspeção', `${dataBr(data)} (a enviar ao ERP)`],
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

/** Monta o relatório de uma inspeção da fila. As pendências seguem a regra do ERP (F8-R05). */
export async function montarRelatorio(f: NaFila): Promise<RelatorioCampo> {
  const e = equipamento(f.nova.equipamento_id);
  if (!e || !campo.dados) throw new Error('Equipamento fora da cópia do celular');
  const n = f.nova;
  const respostas = new Map(n.pendencias.map((r) => [r.pendencia_id, r]));
  const pend = async (texto: string, aberta: string | null, obs: string | null, fs: { sha256: string }[]) =>
    ({ texto, aberta_em: aberta && dataBr(aberta), observacao: obs, fotos: await fotos(fs) });
  const [corrigidas, continuam]: PendenciaDoRelatorio[][] = [[], []];
  for (const p of e.pendencias) {
    const r = respostas.get(p.id);
    const item = n.itens.find((i) => i.id === p.item_id && i.resposta === 'nao_conforme');
    const alvo = r?.corrigida ? corrigidas : continuam;
    alvo.push(await pend(p.texto, p.aberta_em, r?.observacao ?? item?.observacao ?? null, r?.fotos ?? item?.fotos ?? []));
  }
  // item não conforme sem pendência aberta que continua abre uma nova
  const continuaItem = new Set(e.pendencias.filter((p) => !respostas.get(p.id)?.corrigida).map((p) => p.item_id));
  const novas: PendenciaDoRelatorio[] = [];
  for (const i of n.itens.filter((x: ItemRespondido) => x.resposta === 'nao_conforme' && !continuaItem.has(x.id))) {
    novas.push(await pend(i.texto, n.data, i.observacao, i.fotos));
  }
  const itens = [];
  for (const i of n.itens) itens.push({ texto: i.texto, resposta: i.resposta, observacao: i.observacao, fotos: await fotos(i.fotos) });
  const a = campo.dados.ajustes;
  return {
    titulo: a.relatorio_titulo, rodape: a.relatorio_rodape, logo: campo.dados.logo, empresa: campo.dados.empresa,
    ficha: ficha(e, n.data), itens, novas, corrigidas, continuam, observacoes: n.observacoes,
  };
}
