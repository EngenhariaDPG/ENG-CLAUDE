// O que as telas de documentos (GED, 1.1) dividem: os nomes dos tipos e de quem é, a situação pela
// validade, escolher o arquivo (no programa instalado, a janela do Windows; no navegador, o campo de
// arquivo em base64), ver dentro do ERP, abrir no programa padrão e baixar.

import { chamar, executar, noDesktop, tratarErro } from '../../api';
import type { AlvoDocumento, ArquivoNovo, ResumoDocumento, RevisaoDocumento } from '../../gerado/api';

/** Os códigos dos tipos que vêm no ERP (o servidor grava o escrito quando é outro). */
export type TipoDeDocumento =
  | 'art' | 'laudo' | 'projeto' | 'memorial' | 'relatorio' | 'plano' | 'contrato_assinado'
  | 'certificado' | 'licenca' | 'nota' | 'foto' | 'livro' | 'manual' | 'outro';
import { escolherArquivos } from '$lib/canal';
import type { Tom } from '$lib/formato';
import { toast } from '$lib/toast.svelte';

/** Os tipos que vêm no ERP, na ordem das listas (desde a 1.3 dá para escrever outro, como "Boleto"). */
export const TIPOS: Record<TipoDeDocumento, string> = {
  art: 'ART',
  laudo: 'Laudo',
  projeto: 'Projeto',
  memorial: 'Memorial',
  relatorio: 'Relatório',
  plano: 'Plano (PMOC, rigging…)',
  contrato_assinado: 'Contrato ou proposta assinados',
  certificado: 'Certificado',
  licenca: 'Licença, alvará ou certidão',
  nota: 'Nota fiscal ou recibo',
  foto: 'Foto',
  livro: 'Livro do equipamento',
  manual: 'Manual',
  outro: 'Outro',
};

/** De quem pode ser o documento. */
export const ALVOS: Record<AlvoDocumento, string> = {
  empresa: 'A minha empresa',
  parceiro: 'Cliente ou fornecedor',
  contrato: 'Contrato',
  os: 'Ordem de serviço',
  orcamento: 'Orçamento',
  projeto: 'Projeto',
  equipamento: 'Equipamento',
};

/** As rotas de quem é o documento (para o link "ir para"). */
export const ROTA_ALVO: Record<AlvoDocumento, string> = {
  empresa: '/empresa',
  parceiro: '/clientes',
  contrato: '/contratos',
  os: '/os',
  orcamento: '/orcamentos',
  projeto: '/projetos',
  equipamento: '/equipamentos',
};

/** A situação pela validade: o texto e a cor. */
export const SITUACAO: Record<string, [string, Tom]> = {
  vencido: ['vencido', 'vermelho'],
  vencendo: ['vence em breve', 'amarelo'],
  valido: ['válido', 'verde'],
  sem_validade: ['sem validade', 'cinza'],
};

/** O nome do tipo para mostrar: o do ERP ou o que a pessoa escreveu ("Boleto"). */
export function rotuloTipo(t: string): string {
  return (TIPOS as Record<string, string>)[t] ?? t;
}

/** O nome do tipo, curto, para as tabelas ("ART", "Laudo", "Boleto"). */
export function tipoCurto(t: string): string {
  const r = (TIPOS as Record<string, string>)[t];
  return r ? r.split(/[ (,]/)[0] : t;
}

/** Sem acento e em minúsculas, para comparar nomes. */
const simples = (t: string) => t.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().trim();

/** O que se grava a partir do escrito: o código do tipo do ERP quando é ele ("Licença…" → `licenca`), senão o escrito. */
export function valorDoTipo(texto: string): string {
  const t = simples(texto);
  const achado = Object.entries(TIPOS).find(([k, r]) => t === k || t === simples(r) || t === simples(r.split(/[ (,]/)[0]));
  return achado ? achado[0] : texto.trim();
}

/** "Condomínio Exemplo", "CTR-2026-0003 · …" ou "A minha empresa". */
export function deQuem(d: ResumoDocumento): string {
  return d.dados.alvo === 'empresa' ? ALVOS.empresa : (d.alvo_nome ?? ALVOS[d.dados.alvo]);
}

/** O arquivo lido em base64 (sem o prefixo `data:`). */
function base64(arquivo: Blob): Promise<string> {
  return new Promise((ok, falha) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result).split(',', 2)[1] ?? '');
    r.onerror = () => falha(r.error);
    r.readAsDataURL(arquivo);
  });
}

/** O maior arquivo pelo navegador (no programa instalado não há limite prático: vai pelo caminho). */
export const MAX_NAVEGADOR = 100 * 1024 * 1024;

/**
 * Prepara o arquivo para o `documento_anexar`. No programa instalado abre a janela do Windows e
 * manda só o caminho; no navegador usa o arquivo do campo `<input type=file>`. `null` = cancelou.
 */
export async function prepararArquivo(doCampo?: File | null): Promise<(ArquivoNovo & { mostrar: string }) | null> {
  if (doCampo) {
    if (doCampo.size > MAX_NAVEGADOR) {
      toast.erro('Arquivo grande demais para o navegador (até 100 MB). No programa instalado não tem esse limite.');
      return null;
    }
    return { nome: doCampo.name, conteudo: await base64(doCampo), mostrar: doCampo.name };
  }
  if (!noDesktop) return null;
  let caminho: string | undefined;
  try {
    [caminho] = await escolherArquivos();
  } catch (e) {
    // a janela de escolher não abriu: avisa em vez de não fazer nada
    tratarErro(e);
    return null;
  }
  if (!caminho) return null;
  return { caminho, mostrar: caminho.split(/[\\/]/).pop() ?? caminho };
}

/** Os arquivos que dá para ver dentro do ERP (o resto abre no programa do computador). */
export function daParaVer(extensao: string): boolean {
  return ['pdf', 'png', 'jpg', 'jpeg', 'webp', 'gif', 'txt'].includes(extensao.toLowerCase());
}

/** O conteúdo da revisão como endereço temporário (`blob:`), para ver ou baixar. Libere com `URL.revokeObjectURL`. */
export async function endereco(r: RevisaoDocumento): Promise<{ nome: string; url: string; tipo: string } | null> {
  try {
    const c = await chamar('documento_conteudo', { revisao_id: r.id });
    const bytes = Uint8Array.from(atob(c.conteudo), (x) => x.charCodeAt(0));
    return { nome: c.nome, tipo: c.tipo, url: URL.createObjectURL(new Blob([bytes], { type: c.tipo })) };
  } catch (e) {
    tratarErro(e);
    return null;
  }
}

/** Baixa a revisão (no navegador). */
export async function baixar(r: RevisaoDocumento) {
  const e = await endereco(r);
  if (!e) return;
  const a = document.createElement('a');
  a.href = e.url;
  a.download = e.nome;
  a.click();
  setTimeout(() => URL.revokeObjectURL(e.url), 10_000);
}

/** Abre no programa padrão do computador (PDF no leitor, DWG no CAD) ou mostra na pasta; no navegador, baixa. */
export async function abrir(r: RevisaoDocumento, pasta = false) {
  if (!noDesktop) return baixar(r);
  await executar('documento_abrir', { revisao_id: r.id, pasta });
}
