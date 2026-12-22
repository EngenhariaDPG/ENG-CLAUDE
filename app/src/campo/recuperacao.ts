// Levar o que está no celular para um computador novo (fase 32, F32-R01 a F32-R03). Sem tela e sem banco: as
// regras ficam aqui para o teste (`recuperacao.test.ts`); `nucleo.svelte.ts` lê e grava o armazém com elas.
//
// Por que existe: o celular marca cada mudança como enviada e não manda de novo. Se o computador do outro lado foi
// formatado, o ERP novo nunca recebe os clientes, as obras e os equipamentos que só estavam no celular. O "Enviar
// tudo para um computador novo" desmarca o envio (F32-R01); a cópia de segurança grava tudo num arquivo (F32-R02);
// a cópia anterior fica guardada quando a sincronia traria menos equipamentos do que o celular tem (F32-R03).

import type { DadosCampo } from '../erp/gerado/api';
import type { Loja } from './armazem';
import type { MudancaNaFila } from './visao';

/** O nome do formato no arquivo da cópia de segurança (para um "Restaurar" futuro reconhecer). */
export const FORMATO_DA_COPIA = 'eng-campo-copia';

/** A cópia de segurança: cada loja do celular como pares chave → valor. */
export interface CopiaDeSeguranca {
  formato: typeof FORMATO_DA_COPIA;
  versao: 1;
  /** quando foi gerada (ISO) */
  gerada_em: string;
  /** a versão do Eng Campo que gerou */
  app: string;
  lojas: Record<Loja, [string, unknown][]>;
}

/**
 * [F32-R01] A mudança pronta para ir de novo: não enviada, sem o erro antigo. O arquivo anexado no celular volta a
 * citar a cópia local (`anexo-…`), para subir de novo ao cofre do ERP novo (o SHA-256 do cofre antigo não vale lá).
 */
export function paraReenviar(m: MudancaNaFila): MudancaNaFila {
  const copia: MudancaNaFila = JSON.parse(JSON.stringify(m));
  copia.enviada = false;
  copia.erro = null;
  if (copia.mudanca.tipo === 'arquivo' && copia.anexo) {
    copia.mudanca.dados.arquivo.sha256 = copia.anexo;
    copia.mudanca.dados.arquivo.extensao = '';
  }
  return copia;
}

/** [F32-R02] Monta a cópia de segurança. A chave do pareamento fica de fora (só o endereço do ERP vai). */
export function montarCopia(lojas: Record<Loja, [string, unknown][]>, gerada_em: string, app: string): CopiaDeSeguranca {
  const estado = lojas.estado.map(([k, v]): [string, unknown] =>
    k === 'pareamento' && v && typeof v === 'object' ? [k, { url: (v as { url?: string }).url ?? '' }] : [k, v]);
  return { formato: FORMATO_DA_COPIA, versao: 1, gerada_em, app, lojas: { ...lojas, estado } };
}

/** O nome do arquivo da cópia: `eng-campo-copia-2026-12-22-1740.json` (a hora do celular). */
export function nomeDaCopia(agora: Date): string {
  const d = (n: number) => String(n).padStart(2, '0');
  return `eng-campo-copia-${agora.getFullYear()}-${d(agora.getMonth() + 1)}-${d(agora.getDate())}-${d(agora.getHours())}${d(agora.getMinutes())}.json`;
}

/** O que a cópia leva, para o aviso ("3 mudanças, 12 fotos…"). */
export function resumoDaCopia(c: CopiaDeSeguranca): string {
  const n = (l: Loja) => c.lojas[l].length;
  return `${n('mudancas')} mudança(s), ${n('fila')} inspeção(ões) para enviar, ${n('fotos')} foto(s) e ${n('arquivos')} arquivo(s)`;
}

/** O texto em base64 (UTF-8), em pedaços: a cópia com fotos passa de muitos MB e o `btoa` de uma vez estoura. */
export function paraBase64(texto: string): string {
  const bytes = new TextEncoder().encode(texto);
  let saida = '';
  for (let i = 0; i < bytes.length; i += 0x8000) saida += String.fromCharCode(...bytes.subarray(i, i + 0x8000));
  return btoa(saida);
}

/**
 * [F32-R03] A cópia que fica guardada como `dados-anterior` antes da sincronia gravar a nova (ou `null` para não
 * mexer): a de agora, quando a nova traz menos cadastros (equipamentos, clientes e obras: um ERP vazio ou outro); uma
 * anterior maior não é trocada por uma menor.
 */
export function anteriorAGuardar(atual: DadosCampo | null, nova: DadosCampo, anterior: DadosCampo | null | undefined): DadosCampo | null {
  const conta = (d: DadosCampo | null | undefined) =>
    (d?.equipamentos?.length ?? 0) + (d?.clientes?.length ?? 0) + (d?.obras?.length ?? 0);
  if (!atual || conta(nova) >= conta(atual)) return null;
  if (anterior && conta(anterior) > conta(atual)) return null;
  return atual;
}

/**
 * [F32-R01] Os cadastros do computador antigo que a mudança cita e o ERP de agora não tem (ex.: "obra 3"). O id
 * positivo é do ERP; o negativo é do celular e o ERP resolve. Uma mudança que cita um id que o ERP novo não tem não
 * vai: com o banco novo, o mesmo número pode ser de outro cadastro (a obra 3 de lá não é a obra 3 de cá).
 */
export function citaOComputadorAntigo(m: MudancaNaFila, d: DadosCampo | null): string[] {
  const ids = (l: { id: number }[] | undefined) => new Set((l ?? []).map((x) => x.id));
  const equipamentos = new Set((d?.equipamentos ?? []).map((e) => e.resumo.id));
  const conhecidos: Record<string, [string, Set<number>]> = {
    equipamento: ['equipamento', equipamentos],
    equipamento_id: ['equipamento', equipamentos],
    obra: ['obra', ids(d?.obras)],
    obra_id: ['obra', ids(d?.obras)],
    cliente: ['cliente', ids(d?.clientes)],
    parceiro_id: ['cliente', ids(d?.clientes)],
    tipo_id: ['tipo', ids(d?.tipos)],
    pendencia_id: ['pendência', new Set((d?.equipamentos ?? []).flatMap((e) => e.pendencias.map((p) => p.id)))],
  };
  const faltam = new Set<string>();
  // percorre os dados da mudança: qualquer campo com esses nomes, em qualquer nível (a inspeção leva as pendências)
  const andar = (v: unknown) => {
    if (Array.isArray(v)) return v.forEach(andar);
    if (!v || typeof v !== 'object') return;
    for (const [k, x] of Object.entries(v)) {
      const c = conhecidos[k];
      if (c && typeof x === 'number' && x > 0 && !c[1].has(x)) faltam.add(`${c[0]} ${x}`);
      else andar(x);
    }
  };
  andar(m.mudanca.dados);
  return [...faltam];
}
