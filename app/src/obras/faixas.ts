// As faixas de tamanho de quem ainda não abriu a configuração (as mesmas do Rust, `faixas_padrao`), e o tipo do
// tamanho escolhido, num arquivo sem dependências para o estado comum importar.
import type { Faixa } from './gerado/api';
export type { Tamanho } from './obras';

/** Pequena até 500 m², média até 2.000 m², grande acima. */
export function faixasPadrao(): Faixa[] {
  return [
    { nome: 'Pequena', ate: 500 },
    { nome: 'Média', ate: 2000 },
    { nome: 'Grande', ate: null },
  ];
}
