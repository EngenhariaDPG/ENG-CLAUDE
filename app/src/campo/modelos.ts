// Os modelos de checklist no Eng Campo (fase 16, F16-R03): as regras sem banco e sem tela (os testes ficam em
// `fase16.test.ts`).
//
// O Denys cria o modelo no celular (do zero ou de um modelo pronto), corrige e cria o tipo de equipamento que o usa.
// Cada coisa vira uma mudança na fila (`modelo_novo`, `modelo_editado`, `tipo_novo`) e espera a importação no ERP
// ("Vindos do celular"), como o resto. Até lá, `comLocais` põe o modelo e o tipo do celular por cima da cópia do ERP:
// o equipamento novo já escolhe o tipo novo, e a inspeção já segue as perguntas do modelo.

import type { DadosCampo, DadosModelo, ItemChecklistEquipamento, ModeloChecklist, Periodicidade, TipoNoCampo } from '../erp/gerado/api';
import { modeloNovo } from '../erp/telas/equipamentos/modelos/comum';
import type { MudancaNaFila } from './visao';
import { idDoPronto, PRONTOS } from './prontos';
import { resolvedor } from './visao';

/** Uma cópia simples (a cópia do ERP não muda). */
const copia = <T>(x: T): T => JSON.parse(JSON.stringify(x));

/**
 * As perguntas com um id cada (a pergunta nova vem sem id). O ERP faz o mesmo ao gravar (`c1`, `c2`…), mas o celular
 * já usa o id nas respostas da inspeção, antes da importação: por isso o id nasce aqui e o ERP mantém.
 */
export function comIds(itens: ItemChecklistEquipamento[]): ItemChecklistEquipamento[] {
  const usados = new Set<string>();
  return itens.map((i) => {
    let id = i.id.trim();
    if (!id || usados.has(id)) {
      let n = 1;
      while (usados.has(`c${n}`) || itens.some((x) => x.id === `c${n}`)) n++;
      id = `c${n}`;
    }
    usados.add(id);
    return { ...i, id };
  });
}

/** O modelo novo: vazio ou a cópia de um pronto, sem o " (pronto)" no nome. */
export function modeloDoZero(pronto?: DadosModelo): DadosModelo {
  if (!pronto) return modeloNovo();
  return { ...copia(pronto), nome: pronto.nome.replace(/ \(pronto\)$/, '') };
}

/** O tipo de equipamento que usa o modelo: as perguntas dele e a periodicidade escolhida. */
export function tipoDoModelo(nome: string, modeloId: number, modelo: DadosModelo, periodicidade: Periodicidade): TipoNoCampo['dados'] {
  return { nome: nome.trim(), campos: [], checklist: copia(modelo.itens), periodicidade, modelo_id: modeloId };
}

/**
 * A cópia do ERP com os modelos e os tipos do celular por cima (o modelo novo, a correção e o tipo novo que ainda
 * esperam a importação). A correção de um modelo muda também as perguntas dos tipos e dos equipamentos que o usam (no
 * ERP, a inspeção nova segue sempre as perguntas atuais do modelo).
 */
export function comLocais(d: DadosCampo, fila: MudancaNaFila[]): DadosCampo {
  const id = resolvedor(d);
  const modelos: ModeloChecklist[] = copia(d.modelos ?? []);
  const tipos: TipoNoCampo[] = copia(d.tipos);
  const equipamentos = copia(d.equipamentos);
  for (const { mudanca: m } of fila) {
    if (m.tipo === 'modelo_novo' && !modelos.some((x) => x.id === id(m.dados.local_id))) {
      modelos.push({ id: m.dados.local_id, dados: copia(m.dados.dados), pronto: m.dados.pronto ?? null, tipos: 0, arquivado: false });
    } else if (m.tipo === 'modelo_editado') {
      const alvo = modelos.find((x) => x.id === id(m.dados.modelo));
      if (!alvo) continue;
      alvo.dados = copia(m.dados.dados);
      for (const t of tipos.filter((x) => x.dados.modelo_id === alvo.id)) t.dados.checklist = copia(alvo.dados.itens);
      for (const e of equipamentos.filter((x) => x.tipo.modelo_id === alvo.id)) e.checklist = copia(alvo.dados.itens);
    } else if (m.tipo === 'tipo_novo' && !tipos.some((x) => x.id === id(m.dados.local_id))) {
      tipos.push({ id: m.dados.local_id, dados: copia(m.dados.dados) });
    }
  }
  for (const m of modelos) m.tipos = Math.max(m.tipos, tipos.filter((t) => t.dados.modelo_id === m.id).length);
  return { ...d, modelos, tipos, equipamentos };
}

/** Os modelos para a lista: os do ERP e os novos do celular, pelo nome (os prontos de fábrica ficam de fora). */
export function modelosDaLista(d: DadosCampo | null): ModeloChecklist[] {
  const prontos = (m: ModeloChecklist) => ehPronto(m.id);
  return (d?.modelos ?? []).filter((m) => !prontos(m) && !m.arquivado).sort((a, b) => a.dados.nome.localeCompare(b.dados.nome));
}

/** O modelo ou o tipo ainda não entrou no ERP (id provisório que o ERP não aceitou). */
export const doCelular = (d: DadosCampo | null, idLocal: number) => idLocal < 0 && resolvedor(d)(idLocal) < 0 && !ehPronto(idLocal);

/** O id é de um modelo pronto (-101 até o último; a fase 20 pôs a grua no fim, -109). */
function ehPronto(id: number): boolean {
  return id <= idDoPronto(0) && id >= idDoPronto(PRONTOS.length - 1);
}
