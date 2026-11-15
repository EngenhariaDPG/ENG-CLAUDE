// Entrada das telas do complemento Financeiro (ADR 0041, item 6). Construído à parte
// (`pnpm build:financeiro`) em `erp/complementos/financeiro/telas/financeiro.js` e `.css`; o ERP lê do
// pacote assinado, carrega este módulo e chama `montar(elemento, contexto)` dentro da sua janela.
import './financeiro.css';
import { mount, unmount } from 'svelte';
import App from './App.svelte';
import { definirContexto, type ContextoFinanceiro } from './contexto';

/** A versão do contrato das telas com o ERP (o `montar` e o contexto). */
export const CONTRATO_TELAS = 1;

/** Monta as telas do Financeiro em `alvo`; devolve a função que desmonta. */
export function montar(alvo: HTMLElement, contexto: ContextoFinanceiro): () => void {
  definirContexto(contexto);
  const app = mount(App, { target: alvo });
  return () => {
    void unmount(app);
  };
}
