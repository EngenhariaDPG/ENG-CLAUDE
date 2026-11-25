// O que a tela da inspeção (F8-R04, F8-R05) precisa de fora, num lugar só: começar, guardar a foto e
// registrar. No Eng ERP vai direto aos comandos; no Eng Campo (celular, sem internet, etapa E) a mesma
// tela recebe outro `ServicoInspecao`, que guarda no banco do celular e manda na sincronia.

import { chamar } from '../../api';
import type { ComecoInspecao, FotoInspecao, InspecaoCompleta, NovaInspecao } from '../../gerado/api';

/** As três operações da tela da inspeção. */
export interface ServicoInspecao {
  /** O checklist e as pendências abertas do equipamento. */
  comecar(equipamento: number): Promise<ComecoInspecao>;
  /** Guarda uma foto (JPEG em base64, já reduzida) e devolve a referência dela. */
  guardarFoto(nome: string, conteudo: string): Promise<FotoInspecao>;
  /** Mostra uma foto guardada (endereço `data:`). */
  verFoto(foto: FotoInspecao): Promise<string>;
  /** Registra a inspeção pronta. */
  registrar(dados: NovaInspecao): Promise<InspecaoCompleta>;
}

/** O serviço do Eng ERP: os comandos `inspecao_*`. */
export const servicoDoErp: ServicoInspecao = {
  comecar: (equipamento_id) => chamar('inspecao_comecar', { equipamento_id }),
  guardarFoto: (nome, conteudo) => chamar('inspecao_foto_guardar', { nome, conteudo }),
  verFoto: (foto) => chamar('inspecao_foto', { foto }),
  registrar: (dados) => chamar('inspecao_registrar', { dados }),
};

/** O maior lado da foto depois de reduzida (pixels): cabe no relatório e não pesa na sincronia. */
export const LADO_MAXIMO = 1600;

/**
 * Reduz a foto da câmera e regrava como JPEG (endereço `data:`). O navegador aplica a rotação do
 * celular (EXIF) ao desenhar no canvas, então a foto chega de pé no relatório em PDF.
 */
export async function reduzirFoto(arquivo: File): Promise<string> {
  const img = await createImageBitmap(arquivo);
  const escala = Math.min(1, LADO_MAXIMO / Math.max(img.width, img.height));
  const canvas = document.createElement('canvas');
  canvas.width = Math.round(img.width * escala);
  canvas.height = Math.round(img.height * escala);
  canvas.getContext('2d')?.drawImage(img, 0, 0, canvas.width, canvas.height);
  return canvas.toDataURL('image/jpeg', 0.8);
}

/** Um identificador novo para a inspeção (a sincronia não duplica). */
export function novoUuid(): string {
  if (typeof crypto !== 'undefined' && 'randomUUID' in crypto) return crypto.randomUUID();
  return `${Date.now().toString(16)}-${Math.random().toString(16).slice(2)}`;
}
