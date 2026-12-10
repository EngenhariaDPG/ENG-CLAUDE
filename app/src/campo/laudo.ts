// O laudo técnico no Eng Campo (fase 16, F16-R02): as regras sem banco e sem tela (os testes ficam em
// `fase16.test.ts`). O PDF sai no celular (`montarLaudo`, em `relatorio.ts`); o laudo vai ao ERP como a mudança
// `laudo` e lá recebe o número LAU na importação. Até lá, o PDF do celular leva o número provisório.

import type { DadosCampo, DadosLaudo, MudancaCampo } from '../erp/gerado/api';
import type { MudancaNaFila } from './visao';

/** O texto no lugar do número LAU enquanto o laudo não entrou no ERP. */
export const NUMERO_PROVISORIO = 'número provisório (a enviar ao ERP)';

/**
 * A sugestão da inspeção, a mesma do ERP (`laudo::sugerir`, F12-R03): sem pendência aberta, apto; com pendência,
 * apto com restrição, e cada pendência vira uma recomendação ("Corrigir: …"). O Denys muda antes de guardar.
 */
export function sugerirLaudo(abertas: string[]): DadosLaudo {
  if (!abertas.length) {
    return { conclusao: 'apto', parecer: 'Na inspeção, o equipamento atendeu aos itens verificados e está apto a operar.', recomendacoes: [] };
  }
  return {
    conclusao: 'apto_com_restricao',
    parecer: 'Na inspeção, o equipamento apresentou não conformidades. Ele pode operar depois de cumpridas as recomendações abaixo.',
    recomendacoes: abertas.map((t) => `Corrigir: ${t.trim()}`),
  };
}

/** O laudo que o ERP já numerou para a inspeção (vem na cópia, `dados.laudos`). */
export const laudoDoErp = (d: DadosCampo | null, uuid: string) => (d?.laudos ?? []).find((l) => l.inspecao_uuid === uuid)?.laudo;

/** A mudança `laudo` mais nova do celular para a inspeção (a enviada ou a que espera). */
export function laudoNaFila(mudancas: MudancaNaFila[], uuid: string): MudancaNaFila | undefined {
  const doLaudo = mudancas.filter((m) => m.mudanca.tipo === 'laudo' && m.mudanca.dados.inspecao_uuid === uuid);
  return doLaudo[doLaudo.length - 1];
}

/**
 * De onde o formulário começa: o laudo do celular que ainda não entrou no ERP, o laudo do ERP ou a sugestão. O
 * número é o do ERP; com uma mudança nova depois dele (o laudo emitido de novo), o ERP dá outra emissão do mesmo número.
 */
export function laudoInicial(d: DadosCampo | null, mudancas: MudancaNaFila[], uuid: string, abertas: string[]): { dados: DadosLaudo; numero: string } {
  const doErp = laudoDoErp(d, uuid);
  const naFila = laudoNaFila(mudancas, uuid)?.mudanca;
  const dados = naFila?.tipo === 'laudo' ? naFila.dados.dados : (doErp?.dados ?? sugerirLaudo(abertas));
  // cópia simples: a cópia do ERP e a fila são estado do Svelte (o `structuredClone` não copia o proxy)
  return { dados: JSON.parse(JSON.stringify(dados)), numero: doErp?.codigo ?? NUMERO_PROVISORIO };
}

/** A mudança `laudo` da inspeção (o equipamento pode ter o id provisório: o ERP espera o equipamento novo). */
export function mudancaDoLaudo(equipamento: number, inspecaoUuid: string, dados: DadosLaudo): MudancaCampo {
  const limpo = { ...dados, parecer: dados.parecer.trim(), recomendacoes: dados.recomendacoes.map((r) => r.trim()).filter(Boolean) };
  return { tipo: 'laudo', dados: { equipamento, inspecao_uuid: inspecaoUuid, dados: limpo } };
}
