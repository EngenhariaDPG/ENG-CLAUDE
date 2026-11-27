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

/**
 * O texto de um erro para o aviso na tela. Os plugins do Tauri rejeitam com texto puro ou com um
 * objeto (não com `Error`): o `String(objeto)` mostrava "[object Object]" (1.0.1). Os textos em
 * inglês conhecidos dos plugins viram português.
 */
export function textoDoErro(e: unknown): string {
  let t: string;
  if (e instanceof Error) t = e.message;
  else if (typeof e === 'string') t = e;
  else if (e && typeof e === 'object' && typeof (e as { message?: unknown }).message === 'string') t = (e as { message: string }).message;
  else {
    try {
      t = JSON.stringify(e) ?? String(e);
    } catch {
      t = String(e);
    }
  }
  if (/permission to use camera/i.test(t)) return 'O Eng Campo não tem permissão para usar a câmera: permita nas configurações do Android';
  return t || 'Erro sem descrição';
}

/** A leitura foi cancelada pelo botão Cancelar (o plugin rejeita com "cancelled")? */
const foiCancelada = (e: unknown) => /cancel/i.test(textoDoErro(e));

/**
 * A permissão da câmera: pergunta ao Android se ainda não tem. Negada de vez ("não perguntar de
 * novo"), abre as configurações do app e avisa. O `scan` do plugin não pergunta sozinho: sem isto
 * ele falhava com "No permission to use camera" (o erro da 1.0.1).
 */
async function garantirCamera(): Promise<void> {
  const { checkPermissions, requestPermissions, openAppSettings } = await import('@tauri-apps/plugin-barcode-scanner');
  if ((await checkPermissions()) === 'granted') return;
  if ((await requestPermissions()) === 'granted') return;
  await openAppSettings().catch(() => {});
  throw new Error('Sem permissão para a câmera: em Permissões, permita a Câmera para o Eng Campo e toque em "Ler o código QR" de novo');
}

/**
 * Lê um código QR com a câmera; `null` = sem câmera aqui ou leitura cancelada (o RT cola o texto).
 * Modo `windowed`: a câmera fica atrás da página (que fica transparente, classe `lendo-qr`), e a
 * página mostra a moldura e o botão Cancelar (`cancelarLeitura`). No modo tela cheia não havia como
 * sair sem ler um código.
 */
export async function lerQrPelaCamera(): Promise<string | null> {
  if (!noAparelho) return null;
  await garantirCamera();
  const { scan, Format } = await import('@tauri-apps/plugin-barcode-scanner');
  document.documentElement.classList.add('lendo-qr');
  try {
    const r = await scan({ formats: [Format.QRCode], windowed: true });
    return r.content;
  } catch (e) {
    if (foiCancelada(e)) return null;
    throw e;
  } finally {
    document.documentElement.classList.remove('lendo-qr');
  }
}

/** O botão Cancelar da leitura do QR. */
export async function cancelarLeitura(): Promise<void> {
  if (!noAparelho) return;
  const { cancel } = await import('@tauri-apps/plugin-barcode-scanner');
  await cancel().catch(() => {});
}
