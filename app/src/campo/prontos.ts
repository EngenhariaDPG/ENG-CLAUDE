// Fase 13 (F13-R01 e F13-R02): o Eng Campo antes de parear. O celular traz os oito modelos prontos do Eng ERP
// (`modelos_prontos.json`, gerado do Rust pelo teste `f13_r02_modelos_prontos_do_celular_em_dia`) e os mostra como
// tipos de equipamento, com ids negativos (-101 a -109; a grua da fase 20 é a última). O tipo e o modelo do pronto têm o mesmo id; o equipamento
// novo leva a chave do pronto (`modelo_pronto`), e o ERP troca pelo tipo dele ao aceitar (F13-R03).
//
// No modo sem computador, a cópia do ERP é montada aqui (`dadosLocais`), só com a empresa, o RT e o CREA que o Denys
// digitou. Depois de parear, a cópia vem do ERP e os prontos entram por cima dela do mesmo jeito (`comProntos`).

import type { DadosCampo, DadosModelo, ModeloChecklist, TipoNoCampo } from '../erp/gerado/api';
import prontos from '../erp/gerado/modelos_prontos.json';

/** Um modelo pronto como vem do Rust. */
export interface Pronto {
  chave: string;
  dados: DadosModelo;
}

/** Os oito modelos prontos, na ordem do ERP. */
export const PRONTOS = prontos as unknown as Pronto[];

/** O id negativo do tipo (e do modelo) do pronto de posição `k`: -101, -102… */
export const idDoPronto = (k: number) => -101 - k;

/** O nome do pronto sem o " (pronto)" do fim (o nome que o tipo e o modelo ganham). */
export const nomeDoPronto = (p: Pronto) => p.dados.nome.replace(/ \(pronto\)$/, '');

/** O pronto do tipo do celular (id negativo), ou nada. */
export function prontoDoTipo(tipoId: number): Pronto | undefined {
  const k = -101 - tipoId;
  return k >= 0 ? PRONTOS[k] : undefined;
}

/** O tipo de equipamento do pronto: as perguntas dele, conferido a cada mês, com o modelo de mesmo id. */
function tipoDoPronto(p: Pronto, k: number): TipoNoCampo {
  const id = idDoPronto(k);
  return {
    id,
    dados: { nome: nomeDoPronto(p), campos: [], checklist: p.dados.itens, periodicidade: { numero: 1, unidade: 'meses' }, modelo_id: id },
  };
}

/** O modelo do pronto (as assinaturas pedidas e o relatório em blocos). */
function modeloDoPronto(p: Pronto, k: number): ModeloChecklist {
  return { id: idDoPronto(k), dados: p.dados, pronto: p.chave, tipos: 0, arquivado: false };
}

/**
 * A cópia do ERP com os tipos e os modelos prontos por cima (sempre os oito: o equipamento novo ainda na fila acha o tipo
 * dele mesmo depois de parear). Não mexe na cópia recebida.
 */
export function comProntos(d: DadosCampo): DadosCampo {
  return {
    ...d,
    tipos: [...d.tipos.filter((t) => t.id > 0), ...PRONTOS.map(tipoDoPronto)],
    modelos: [...(d.modelos ?? []).filter((m) => m.id > 0), ...PRONTOS.map(modeloDoPronto)],
  };
}

/**
 * Os prontos para escolher no equipamento novo: some o que um tipo do ERP já usa (F13-R02 passo 3). Desde a
 * fase 16 (F16-R03) todos os modelos descem, também os sem tipo; por isso o pronto só some quando um tipo do ERP
 * usa o modelo feito dele.
 */
export function prontosParaEscolher(d: DadosCampo | null): TipoNoCampo[] {
  const emUso = new Set((d?.tipos ?? []).filter((t) => t.id > 0).map((t) => t.dados.modelo_id));
  const usados = new Set(
    (d?.modelos ?? []).filter((m) => m.id > 0 && m.pronto && emUso.has(m.id)).map((m) => m.pronto),
  );
  return PRONTOS.map(tipoDoPronto).filter((_, k) => !usados.has(PRONTOS[k].chave));
}

/** O que o Denys digita ao começar sem o computador (tudo opcional). */
export interface Inicio {
  empresa: string;
  rt_nome: string;
  rt_crea: string;
}

/** A cópia do modo sem computador: vazia, com a empresa, o RT e o CREA para o relatório em PDF (F13-R01). */
export function dadosLocais(i: Inicio): DadosCampo {
  const ou = (t: string) => t.trim() || null;
  return {
    gerado_em: '',
    empresa: i.empresa.trim(),
    rt_nome: ou(i.rt_nome),
    rt_crea: ou(i.rt_crea),
    ajustes: { aviso_dias: 7, relatorio_titulo: 'Relatório de inspeção', relatorio_rodape: null, relatorio_logo: null },
    logo: null,
    equipamentos: [],
    clientes: [],
    tipos: [],
    obras: [],
    arquivos: [],
    mudancas: [],
    modelos: [],
    imagens: [],
    logos_clientes: [],
  };
}
