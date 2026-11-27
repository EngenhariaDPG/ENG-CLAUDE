<script lang="ts">
  // Os documentos de um cliente, contrato, OS ou orçamento, dentro da tela dele (GED, 1.1). No
  // contrato, na OS e no orçamento, em cima vem o que os serviços pedem (do catálogo: "gera Laudo
  // NR-13", "exige ART") e se já tem anexado; "Anexar" no que falta abre o "Novo documento" com o
  // nome sugerido. No cliente e no projeto (1.2), a lista traz também os dos contratos, OS e orçamentos deles.
  import { chamar, tratarErro } from '../api';
  import type { AlvoDocumento, DocumentoPedido, ResumoDocumento } from '../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import { ancora } from '$lib/markdown';
  import NovoDocumento from './NovoDocumento.svelte';
  import { deQuem, SITUACAO, tipoCurto, type TipoDeDocumento } from '../telas/documentos/comum';

  let { alvo, id, nome = '' }: { alvo: Exclude<AlvoDocumento, 'empresa'>; id: number; nome?: string } = $props();
  let lista = $state<ResumoDocumento[]>([]);
  let pedidos = $state<DocumentoPedido[]>([]);
  let novo = $state<{ tipo: TipoDeDocumento; titulo: string } | null>(null);

  async function carregar() {
    try {
      // o cliente e o projeto mostram também os documentos dos contratos, OS e orçamentos deles
      const filtro = alvo === 'parceiro' ? { parceiro_id: id } : alvo === 'projeto' ? { projeto_id: id } : { alvo, alvo_id: id };
      lista = await chamar('documento_listar', filtro);
      pedidos = alvo === 'parceiro' ? [] : await chamar('documento_pendentes', { alvo, id });
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void id;
    carregar();
  });

  /** O tipo provável pelo nome que o catálogo dá ("Laudo NR-13" → laudo). */
  function tipoDoNome(n: string): TipoDeDocumento {
    const t = ancora(n); // minúsculas, sem acento, palavras separadas por hífen
    const pares: [string, TipoDeDocumento][] = [
      ['art', 'art'], ['laudo', 'laudo'], ['projeto', 'projeto'], ['memorial', 'memorial'], ['relatorio', 'relatorio'],
      ['plano', 'plano'], ['pmoc', 'plano'], ['certificado', 'certificado'], ['licenca', 'licenca'], ['alvara', 'licenca'], ['foto', 'foto'], ['livro', 'livro'], ['manual', 'manual'],
    ];
    return pares.find(([p]) => t.split('-').includes(p) || t.startsWith(p))?.[1] ?? 'outro';
  }
  const faltam = $derived(pedidos.filter((p) => !p.documento_id).length);
</script>

<section class="card">
  <div class="card-titulo">
    Documentos
    {#if faltam}<Badge texto="{faltam} faltando" tom="amarelo" />{/if}
    <button class="btn btn-sm ml-auto" onclick={() => (novo = { tipo: 'outro', titulo: '' })}>Anexar documento</button>
  </div>
  {#if pedidos.length}
    <div class="flex flex-wrap gap-2 border-b border-borda px-4 py-2.5 t-legenda">
      <span class="text-texto-3">Os serviços pedem:</span>
      {#each pedidos as p (p.nome)}
        {#if p.documento_id}
          <a class="inline-flex items-center gap-1 text-ok hover:underline" href="#/documentos/{p.documento_id}" title="{p.tipo === 'exige' ? 'Exige' : 'Gera'} · {p.servico}">✓ {p.nome}</a>
        {:else}
          <span class="inline-flex items-center gap-1 text-alerta" title="{p.tipo === 'exige' ? 'Exige' : 'Gera'} · {p.servico}">
            ○ {p.nome}
            <button class="btn btn-fantasma btn-sm" onclick={() => (novo = { tipo: tipoDoNome(p.nome), titulo: p.nome })}>Anexar</button>
          </span>
        {/if}
      {/each}
    </div>
  {/if}
  <table class="tabela">
    <tbody>
      {#each lista as d (d.id)}
        <tr class="clicavel" onclick={() => ir(`/documentos/${d.id}`)}>
          <td class="w-20 t-legenda">{tipoCurto(d.dados.tipo)}</td>
          <td><span class="font-medium">{d.dados.titulo}</span>{#if d.dados.numero}<span class="ml-1 t-legenda text-texto-3">nº {d.dados.numero}</span>{/if}
            {#if (alvo === 'parceiro' || alvo === 'projeto') && d.dados.alvo !== alvo}<div class="t-legenda text-texto-3">{deQuem(d)}</div>{/if}</td>
          <td class="whitespace-nowrap t-legenda">{d.dados.validade ? `até ${dataBr(d.dados.validade)}` : ''}
            {#if d.situacao === 'vencido' || d.situacao === 'vencendo'}<Badge texto={SITUACAO[d.situacao][0]} tom={SITUACAO[d.situacao][1]} />{/if}</td>
          <td class="t-legenda text-texto-2">{d.arquivo ?? 'sem arquivo'}</td>
        </tr>
      {:else}
        <tr><td class="py-3 text-center t-legenda text-texto-3">Nenhum documento. ART, laudos, projetos e o contrato assinado ficam aqui.</td></tr>
      {/each}
    </tbody>
  </table>
</section>

<NovoDocumento bind:aberto={() => novo !== null, (v) => { if (!v) novo = null; }} {alvo} alvoId={id} alvoNome={nome}
  tipo={novo?.tipo ?? 'outro'} titulo={novo?.titulo ?? ''} onsalvo={carregar} />
