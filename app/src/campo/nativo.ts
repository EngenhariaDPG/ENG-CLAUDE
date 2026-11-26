// O que só o aparelho faz (fase 8, F8-R06 e F8-R07): gerar o PDF (Rust, `erp/apps/campo`, com o
// `eng-erp-inspecao-base::pdf`), abrir o compartilhar do Android (e-mail, WhatsApp…) e ler o código QR com a câmera. No Eng Campo
// instalado vai pelo Tauri (`invoke`); no navegador dos testes (sem o Tauri), cada função faz uma
// versão simulada e anota o pedido em `window.__campo` para o `fase8.py` conferir.

import type { RelatorioCampo } from './relatorio';

/** Estamos dentro do app instalado (Tauri)? */
export const noAparelho = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

/** O que a versão simulada anotou (só no navegador dos testes). */
interface Anotacoes {
  pdfs: RelatorioCampo[];
  compartilhados: string[];
}
function anotacoes(): Anotacoes {
  const w = window as unknown as { __campo?: Anotacoes };
  w.__campo ??= { pdfs: [], compartilhados: [] };
  return w.__campo;
}

async function invocar<T>(cmd: string, args: Record<string, unknown>): Promise<T> {
  const { invoke } = await import('@tauri-apps/api/core');
  return invoke<T>(cmd, args);
}

/** Gera o PDF e devolve o caminho do arquivo no aparelho. */
export async function gerarPdf(nome: string, r: RelatorioCampo): Promise<string> {
  if (noAparelho) return invocar<string>('gerar_pdf', { nome, relatorio: r });
  anotacoes().pdfs.push(r);
  return `simulado/${nome}`;
}

/** Abre o compartilhar do Android com o PDF. */
export async function compartilhar(caminho: string): Promise<void> {
  if (noAparelho) {
    // o plugin `sharekit` abre o menu do Android (e-mail, WhatsApp…) com o arquivo
    const { shareFile } = await import('@choochmeque/tauri-plugin-sharekit-api');
    return shareFile(`file://${caminho}`, { mimeType: 'application/pdf', title: 'Relatório de inspeção' });
  }
  anotacoes().compartilhados.push(caminho);
}

/** Lê um código QR com a câmera; `null` = sem câmera (o RT cola o texto). */
export async function lerQrPelaCamera(): Promise<string | null> {
  if (!noAparelho) return null;
  const { scan, Format } = await import('@tauri-apps/plugin-barcode-scanner');
  const r = await scan({ formats: [Format.QRCode], windowed: false });
  return r.content;
}
