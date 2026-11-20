// O que as telas da OS dividem: rótulos de status, origens, situações do checklist e gravidades, e
// a redução das fotos antes de mandar (o celular tira fotos enormes; 1600 px bastam no relatório).

import type { Gravidade, OrigemOs, SituacaoItem, StatusOs } from '../../gerado/api';
import type { Tom } from '$lib/formato';

/** Rótulo e cor de cada status. */
export const STATUS: Record<StatusOs, [string, Tom]> = {
  aberta: ['aberta', 'cinza'],
  em_execucao: ['em execução', 'azul'],
  concluida: ['concluída', 'verde'],
  cancelada: ['cancelada', 'cinza'],
};

/** De onde a OS veio. */
export const ORIGENS: Record<OrigemOs, string> = {
  contrato: 'do contrato',
  orcamento: 'do orçamento',
  avulsa: 'avulsa',
};

/** Os botões da situação de cada item do checklist (rótulo curto, rótulo longo, cor). */
export const SITUACOES: [SituacaoItem, string, string][] = [
  ['ok', 'OK', 'Conforme / feito'],
  ['nao_ok', 'Não OK', 'Não conforme'],
  ['nao_se_aplica', 'N/A', 'Não se aplica'],
];

/** As gravidades da não conformidade. */
export const GRAVIDADES: Record<Gravidade, string> = {
  baixa: 'Baixa (melhoria)',
  media: 'Média (corrigir em breve)',
  alta: 'Alta (risco: corrigir já)',
};

/** O maior lado da foto reduzida, em pixels. */
export const LADO_MAXIMO = 1600;

/** As medidas da foto reduzida: cabe em `max` × `max` sem distorcer (fotos menores ficam como estão). */
export function medidas(largura: number, altura: number, max = LADO_MAXIMO): [number, number] {
  const f = Math.min(1, max / Math.max(largura, altura));
  return [Math.round(largura * f), Math.round(altura * f)];
}

/**
 * Reduz a foto no navegador e devolve o JPEG em base64 (`data:`), pronto para `os_foto_anexar`.
 * Se o navegador não conseguir abrir a imagem (formato estranho), devolve o arquivo como veio.
 */
export async function reduzirFoto(arquivo: File): Promise<{ nome: string; conteudo: string }> {
  const original = await new Promise<string>((ok, erro) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result));
    r.onerror = () => erro(r.error);
    r.readAsDataURL(arquivo);
  });
  try {
    const img = new Image();
    await new Promise((ok, erro) => {
      img.onload = ok;
      img.onerror = erro;
      img.src = original;
    });
    const [l, a] = medidas(img.naturalWidth, img.naturalHeight);
    const tela = document.createElement('canvas');
    tela.width = l;
    tela.height = a;
    tela.getContext('2d')?.drawImage(img, 0, 0, l, a);
    return { nome: arquivo.name.replace(/\.[^.]+$/, '') + '.jpg', conteudo: tela.toDataURL('image/jpeg', 0.85) };
  } catch {
    return { nome: arquivo.name, conteudo: original };
  }
}
