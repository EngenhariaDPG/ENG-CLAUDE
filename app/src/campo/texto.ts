// O texto das buscas do Eng Campo (fase 15): sem acento e sem maiúscula, como a busca do ERP (`eng_norm`).

/** O texto sem acento, em minúsculas e sem espaço nas pontas. */
export function normal(t: string): string {
  return t.normalize('NFD').replace(/\p{Diacritic}/gu, '').toLowerCase().trim();
}

/** Algum dos `campos` tem todas as palavras da `busca` (a busca vazia acha tudo). */
export function achou(busca: string, ...campos: (string | null | undefined)[]): boolean {
  const palavras = normal(busca).split(/\s+/).filter(Boolean);
  if (!palavras.length) return true;
  const tudo = normal(campos.filter(Boolean).join(' '));
  return palavras.every((p) => tudo.includes(p));
}

/** O CNPJ só com os números, ou vazio quando não tem 14. */
export function cnpjLimpo(t: string): string | null {
  const n = t.replace(/\D/g, '');
  return n.length === 14 ? n : null;
}

/** O CNPJ com a máscara (00.000.000/0000-00). */
export function cnpjComMascara(n: string): string {
  return n.replace(/^(\d{2})(\d{3})(\d{3})(\d{4})(\d{2})$/, '$1.$2.$3/$4-$5');
}
