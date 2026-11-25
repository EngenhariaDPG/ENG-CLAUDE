// Criar uma coisa nova no ERP (fase 6 do acabamento, F6-R04, docs/acabamento/fase-6.md): toda
// criação abre uma janela curta, só com os campos mínimos, e depois de salvar abre a ficha da coisa
// nova, onde o resto se completa.
//
//   criar('orcamento')                       // da lista, da paleta (Ctrl+K), do Hoje
//   criar('orcamento', { cliente: 12 })      // da ficha do cliente: o cliente vem travado
//   criar('os', { projeto: 3 })              // de dentro do projeto: o cliente vem dele e liga ao projeto
//
// A janela fica em `ui/criar/Criar.svelte`, montada uma vez no App. Os endereços antigos
// (`#/orcamentos/novo`, `#/clientes/novo`…) continuam valendo: abrem a mesma janela sobre a lista
// (`telas/CriarPelaRota.svelte`).

/** O que dá para criar pela janela curta. */
export type Criavel = 'cliente' | 'projeto' | 'orcamento' | 'contrato' | 'os' | 'equipamento' | 'obra';

/** A janela de criar aberta agora (`tipo` nulo = nenhuma). */
export const criacao = $state<{ tipo: Criavel | null; cliente: number | null; projeto: number | null }>({
  tipo: null,
  cliente: null,
  projeto: null,
});

/** Abre a janela de criar `tipo`; `cliente` trava o cliente; `projeto` vem dele e liga ao projeto. */
export function criar(tipo: Criavel, opcoes: { cliente?: number | null; projeto?: number | null } = {}): void {
  criacao.cliente = opcoes.cliente ?? null;
  criacao.projeto = opcoes.projeto ?? null;
  criacao.tipo = tipo;
}
