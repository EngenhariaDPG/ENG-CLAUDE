// O que só o aparelho faz (fase 8, F8-R06, F8-R07 e F8-R14): gerar o PDF (Rust, `erp/apps/campo`, com o
// `eng-erp-inspecao-base::pdf`), abrir o compartilhar do Android (e-mail, WhatsApp…) e abrir um arquivo do
// equipamento (a ART, o manual) num aplicativo do celular. O código QR é lido pela página (`leitorQr.ts`). No Eng Campo
// instalado vai pelo Tauri (`invoke`); no navegador dos testes (sem o Tauri), cada função faz uma
// versão simulada e anota o pedido em `window.__campo` para o `fase8.py` conferir. Fase 16 (F16-R03): a prévia do modelo.

import type { DadosModelo } from '../erp/gerado/api';
import type { RelatorioCampo } from './relatorio';

/** Estamos dentro do app instalado (Tauri)? */
export const noAparelho = typeof window !== 'undefined' && '__TAURI_INTERNALS__' in window;

/** O que a versão simulada anotou (só no navegador dos testes). */
interface Anotacoes {
  pdfs: RelatorioCampo[];
  compartilhados: string[];
  /** os arquivos abertos (o nome e o tamanho do conteúdo em base64) */
  abertos: { nome: string; tamanho: number }[];
  /** F16-R03: as prévias de modelo pedidas (o nome do modelo e se é o laudo) */
  previas?: { nome: string; laudo: boolean }[];
}
function anotacoes(): Anotacoes {
  const w = window as unknown as { __campo?: Anotacoes };
  w.__campo ??= { pdfs: [], compartilhados: [], abertos: [] };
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

/** Abre o compartilhar do Android com o arquivo (o PDF do relatório, por padrão). */
export async function compartilhar(caminho: string, tipo = 'application/pdf', titulo = 'Relatório de inspeção'): Promise<void> {
  if (noAparelho) {
    // o plugin `sharekit` abre o menu do Android (e-mail, WhatsApp, o leitor de PDF…) com o arquivo
    const { shareFile } = await import('@choochmeque/tauri-plugin-sharekit-api');
    return shareFile(`file://${caminho}`, { mimeType: tipo, title: titulo });
  }
  anotacoes().compartilhados.push(caminho);
}

/**
 * Abre um arquivo do equipamento guardado no celular (F8-R14 passo 4), sem internet. No aparelho, grava
 * uma cópia na pasta do app (comando `guardar_arquivo`) e abre o menu do Android para escolher o
 * aplicativo (o leitor de PDF, a galeria). No navegador, baixa o arquivo.
 */
export async function abrirArquivo(nome: string, tipo: string, conteudo: string): Promise<void> {
  if (noAparelho) {
    const caminho = await invocar<string>('guardar_arquivo', { nome, conteudo });
    return compartilhar(caminho, tipo, nome);
  }
  anotacoes().abertos.push({ nome, tamanho: conteudo.length });
  const a = document.createElement('a');
  a.href = `data:${tipo};base64,${conteudo}`;
  a.download = nome;
  a.click();
}

/** O que a prévia do modelo leva (o espelho de `PreviaDaTela`, em `erp/apps/campo/src/lib.rs`). */
export interface PedidoDePrevia {
  modelo: DadosModelo;
  laudo: boolean;
  titulo: string;
  rodape: string | null;
  empresa: string;
  logo: string | null;
  imagens: [string, string][];
}

/**
 * A prévia do modelo em PDF (F16-R03), com os dados de exemplo, feita no aparelho. Devolve o PDF em base64. O modelo
 * incompleto (sem nome, pergunta sem texto) volta com o motivo. No navegador dos testes, um PDF mínimo.
 */
export async function previaModelo(pedido: PedidoDePrevia): Promise<string> {
  if (noAparelho) return (await invocar<string>('previa_modelo', { pedido })).split(',', 2)[1] ?? '';
  if (!pedido.modelo.nome.trim()) throw new Error('Dê um nome ao modelo');
  (anotacoes().previas ??= []).push({ nome: pedido.modelo.nome, laudo: pedido.laudo });
  return btoa('%PDF-1.5 previa simulada');
}

/**
 * O texto de um erro para o aviso na tela. Os plugins do Tauri rejeitam com texto puro ou com um
 * objeto (não com `Error`): o `String(objeto)` mostrava "[object Object]" (1.0.1).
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
  return t || 'Erro sem descrição';
}

