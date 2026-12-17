// [F25-R03] Os filtros que a lista da base da Receita passa para a campanha nova ("Criar campanha com estes filtros"):
// a lista grava aqui e vai para /campanhas/nova?da_base=1; a campanha nova lê uma vez e limpa.
import type { Filtros } from '$lib/tipos';

/** Os filtros esperando a campanha nova (vazio = nenhum). */
export const filtrosDaBase = $state({ filtros: null as Filtros | null });
