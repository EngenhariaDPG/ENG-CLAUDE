// O formato da pergunta na tela da inspeção (fase 11, F11-R01 e F11-R05), igual no Eng ERP e no Eng Campo: a
// resposta que o valor dá (a medição fora da faixa e o sim ou não diferente do certo são "não conforme"), a faixa
// aceitável em texto e o valor como sai no relatório. É o espelho de `inspecao-base/src/checklist.rs`: o servidor
// confere de novo ao registrar, então a tela e o PDF do celular mostram o mesmo que o ERP grava.

import type { ItemChecklistEquipamento, Resposta, Responsavel } from '../../gerado/api';

/** A definição da pergunta (o formato e o que ele pede). */
export type Definicao = Pick<ItemChecklistEquipamento, 'formato' | 'unidade' | 'minimo' | 'maximo' | 'opcoes' | 'esperado'>;

/** O número escrito no celular ("12,5", "12.5", " 230 "); `null` quando não é número. */
export function numero(valor: string): number | null {
  const t = valor.trim().replace(',', '.');
  if (!t) return null;
  const n = Number(t);
  return Number.isFinite(n) ? n : null;
}

/** A resposta que o valor dá; `null` quando o formato não calcula (conformidade) ou o valor não serve. */
export function respostaDoValor(d: Definicao, valor: string | null | undefined): Resposta | null {
  const v = (valor ?? '').trim();
  switch (d.formato ?? 'conformidade') {
    case 'conformidade':
      return null;
    case 'medicao': {
      const n = numero(v);
      if (n === null) return null;
      const dentro = (d.minimo == null || n >= d.minimo) && (d.maximo == null || n <= d.maximo);
      return dentro ? 'conforme' : 'nao_conforme';
    }
    case 'sim_nao': {
      if (v !== 'sim' && v !== 'nao') return null;
      if (d.esperado == null) return 'informado';
      return (v === 'sim') === d.esperado ? 'conforme' : 'nao_conforme';
    }
    case 'lista':
      return (d.opcoes ?? []).includes(v) ? 'informado' : null;
    case 'texto':
      return v ? 'informado' : null;
  }
}

/** O número com vírgula ("2,5"). */
const comVirgula = (n: number) => String(n).replace('.', ',');

/** A faixa aceitável da medição ("de 200 a 240 V", "até 10 ohm", "a partir de 1500 kgf"); `null` sem limites. */
export function faixa(d: Definicao): string | null {
  const u = d.unidade ? ` ${d.unidade}` : '';
  const [a, b] = [d.minimo, d.maximo];
  if (a != null && b != null) return `de ${comVirgula(a)} a ${comVirgula(b)}${u}`;
  if (b != null) return `até ${comVirgula(b)}${u}`;
  if (a != null) return `a partir de ${comVirgula(a)}${u}`;
  return null;
}

/** O valor como sai no relatório ("232 V (de 200 a 240 V)", "Sim"); `null` quando não há valor. */
export function valorParaLer(d: Definicao, valor: string | null | undefined): string | null {
  const v = (valor ?? '').trim();
  if (!v) return null;
  switch (d.formato ?? 'conformidade') {
    case 'medicao': {
      const u = d.unidade ? ` ${d.unidade}` : '';
      const f = faixa(d);
      return f ? `${v}${u} (${f})` : `${v}${u}`;
    }
    case 'sim_nao':
      return v === 'sim' ? 'Sim' : v === 'nao' ? 'Não' : v;
    default:
      return v;
  }
}

/** A pergunta pede foto e ainda não tem (o "não se aplica" dispensa). */
export const faltaFoto = (i: { foto_obrigatoria?: boolean; resposta: Resposta | null; fotos: unknown[] }) =>
  !!i.foto_obrigatoria && i.resposta !== 'nao_se_aplica' && !i.fotos.length;

/**
 * O texto da pendência fora do checklist como fica gravado no ERP (fase 14, F14-R02): "Categoria: texto", até 300
 * letras. É o espelho de `PendenciaForaDoChecklist::texto_da_pendencia` no Rust.
 */
export function textoDaPendencia(p: { texto: string; categoria?: string | null }): string {
  const c = p.categoria?.trim();
  return [...(c ? `${c}: ${p.texto.trim()}` : p.texto.trim())].slice(0, 300).join('');
}

/**
 * O responsável que vai na resposta a uma pendência da última visita (fase 18, F18-R01): só quando o RT trocou; sem
 * troca, nada (o servidor mantém o que estava e não audita à toa).
 */
export function trocaDeResponsavel(escolhido: Responsavel | null | undefined, antes: Responsavel | null | undefined): Responsavel | null {
  const atual = antes ?? 'dono';
  return escolhido && escolhido !== atual ? escolhido : null;
}

/** O nome de quem resolve, como sai na tela e no PDF: o nome do dono do equipamento ou "Obra" (F18-R03). */
export const nomeDoResponsavel = (r: Responsavel | null | undefined, dono: string) =>
  r === 'obra' ? 'Obra' : dono.trim() || 'Dono do equipamento';
