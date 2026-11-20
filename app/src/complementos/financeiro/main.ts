// Entrada das telas do complemento Financeiro (ADR 0041, item 6). Construído à parte
// (`pnpm build:financeiro`) em `erp/complementos/financeiro/telas/financeiro.js` e `.css`; o ERP lê do
// pacote assinado, carrega este módulo e chama `montar(elemento, contexto)` dentro da sua janela.
import './financeiro.css';
import { mount, unmount } from 'svelte';
import App from './App.svelte';
import { definirContexto, type ContextoFinanceiro } from './contexto';

/** A versão do contrato das telas com o ERP (o `montar` e o contexto). */
export const CONTRATO_TELAS = 1;

/**
 * Monta as telas do Financeiro em `alvo`; devolve a função que desmonta. `pagina` (1.4, F3-R12):
 * `cadastros` monta só as contas e o plano de contas, para as Configurações do ERP.
 */
export function montar(alvo: HTMLElement, contexto: ContextoFinanceiro, pagina?: 'cadastros'): () => void {
  definirContexto(contexto);
  const app = mount(App, { target: alvo, props: { pagina } });
  return () => {
    void unmount(app);
  };
}
