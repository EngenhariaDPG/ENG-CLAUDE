// A busca do Ctrl+K no Eng ERP (1.4, ADR 0049): procura ao mesmo tempo nos clientes e fornecedores,
// projetos, orçamentos, contratos, OS e documentos, usando a busca que cada lista já tem (`*_listar`
// com `busca`). Até 5 de cada, na ordem em que as listas devolvem.

import { chamar } from './api';
import type { Achado } from '$lib/ui/Paleta.svelte';

const MAX = 5;

/** Tudo o que casa com o texto, já com a tela que abre. Uma lista que falhar não derruba as outras. */
export async function buscarNoErp(texto: string): Promise<Achado[]> {
  const busca = texto.trim();
  const cada = await Promise.allSettled([
    chamar('parceiro_listar', { busca }).then((l) =>
      l.slice(0, MAX).map((p) => ({
        titulo: p.nome_fantasia ?? p.nome,
        dica: `${p.cliente ? 'Cliente' : 'Fornecedor'}${p.cidade ? ' · ' + p.cidade : ''}${p.documento ? ' · ' + p.documento : ''}`,
        caminho: `/clientes/${p.id}`,
      })),
    ),
    chamar('projeto_listar', { busca }).then((l) =>
      l.slice(0, MAX).map((p) => ({ titulo: p.dados.titulo, dica: `Projeto · ${p.codigo} · ${p.parceiro_nome}`, caminho: `/projetos/${p.id}` })),
    ),
    chamar('orcamento_listar', { busca }).then((l) =>
      l.slice(0, MAX).map((o) => ({ titulo: o.titulo, dica: `Orçamento · ${o.codigo} rev. ${o.revisao} · ${o.parceiro_nome}`, caminho: `/orcamentos/${o.id}` })),
    ),
    chamar('contrato_listar', { busca }).then((l) =>
      l.slice(0, MAX).map((c) => ({ titulo: c.titulo, dica: `Contrato · ${c.codigo} · ${c.parceiro_nome}`, caminho: `/contratos/${c.id}` })),
    ),
    chamar('os_listar', { busca }).then((l) =>
      l.slice(0, MAX).map((o) => ({ titulo: o.titulo, dica: `OS · ${o.codigo} · ${o.parceiro_nome}`, caminho: `/os/${o.id}` })),
    ),
    chamar('documento_listar', { busca }).then((l) =>
      l.slice(0, MAX).map((d) => ({ titulo: d.dados.titulo, dica: `Documento · ${d.codigo}${d.alvo_nome ? ' · ' + d.alvo_nome : ''}`, caminho: `/documentos/${d.id}` })),
    ),
  ]);
  return cada.flatMap((r) => (r.status === 'fulfilled' ? r.value : []));
}
