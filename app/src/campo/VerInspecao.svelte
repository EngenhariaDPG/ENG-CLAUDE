<script lang="ts">
  // Uma inspeção no celular (fase 15, F15-R05): as respostas, as pendências fora do checklist, as observações e as
  // assinaturas; "Relatório em PDF" (feito no celular) e "Corrigir" (a mesma tela da inspeção). A que já está no ERP
  // mostra a versão corrigida quando há correção esperando.
  // Fase 16 (F16-R02): "Laudo técnico" abre o laudo da inspeção (o do ERP, com o número, ou o novo).
  // Fase 18 (F18-R04): na obra com "só a parte da obra", "Relatório da obra" gera o PDF só com a parte dela.
  import { data as dataBr } from '$lib/formato';
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import { toast } from '$lib/toast.svelte';
  import { RESPOSTA } from '../erp/telas/equipamentos/comum';
  import { textoDaPendencia, valorParaLer } from '../erp/ui/inspecao/formato';
  import { listarInspecoes, naoConformes, ROTULO_SITUACAO } from './inspecoes';
  import { laudoDoErp } from './laudo';
  import { compartilhar, gerarPdf, textoDoErro } from './nativo';
  import { campo, equipamento } from './nucleo.svelte';
  import { ir } from './navegacao.svelte';
  import { montarRelatorio } from './relatorio';

  let { uuid }: { uuid: string } = $props();
  const i = $derived(listarInspecoes(campo.dados, campo.fila, campo.mudancas).find((x) => x.uuid === uuid));
  const e = $derived(i ? equipamento(i.equipamento_id) : undefined);
  const laudo = $derived(laudoDoErp(campo.dados, uuid));

  // F18-R04: a obra do equipamento pede o relatório só com a parte dela
  const soDaObra = $derived(!!e?.obra?.relatorio_so_da_obra);

  /**
   * O PDF feito no celular e o compartilhar do Android (a do ERP sai com o número dela e as fotos do celular). Com
   * `daObra`, o relatório da obra só com a parte dela (F18-R04); sem, o completo de sempre (o do dono do equipamento).
   */
  async function relatorio(daObra = false) {
    if (!i) return;
    try {
      const nome = `${daObra ? 'relatorio-obra' : 'inspecao'}-${i.codigo ?? i.data}-${i.equipamento_id}.pdf`;
      const r = await montarRelatorio({ nova: i.nova }, i.codigo);
      await compartilhar(await gerarPdf(nome, { ...r, so_da_obra: daObra }));
    } catch (x) {
      toast.erro(textoDoErro(x));
    }
  }
</script>

{#if i}
  {@const n = i.nova}
  <section class="space-y-3" data-ver-inspecao={uuid}>
    <div class="flex items-start justify-between gap-2">
      <div>
        <h1 class="t-pagina font-semibold">{e?.resumo.identificacao ?? 'Equipamento'}</h1>
        <p class="t-legenda text-texto-2">{dataBr(n.data)}{i.codigo ? ` · ${i.codigo}` : ''}{e?.obra ? ` · ${e.obra.nome}` : ''}</p>
        <span class="mt-1 inline-block rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA.cinza}">{ROTULO_SITUACAO[i.situacao]}</span>
      </div>
      <button class="btn min-h-11 shrink-0" disabled={!e} onclick={() => ir({ nome: 'corrigir-inspecao', uuid })} data-corrigir-inspecao>Corrigir</button>
    </div>
    <button class="btn btn-primario min-h-11 w-full justify-center" disabled={!e} onclick={() => relatorio()} data-relatorio>Relatório em PDF e compartilhar</button>
    {#if soDaObra}<button class="btn min-h-11 w-full justify-center" disabled={!e} onclick={() => relatorio(true)} data-relatorio-da-obra>Relatório da obra (só a parte dela)</button>{/if}
    <button class="btn min-h-11 w-full justify-center" disabled={!e} onclick={() => ir({ nome: 'laudo', uuid })} data-abrir-laudo>
      Laudo técnico{laudo ? ` ${laudo.codigo}` : ''}</button>
    {#if i.origem === 'erp'}<p class="t-legenda text-texto-3">O PDF do celular leva as fotos que estão nele; o do ERP tem todas.</p>{/if}

    <p class="t-legenda {naoConformes(n) ? 'text-perigo' : 'text-texto-3'}">{n.itens.length} perguntas · {naoConformes(n)} não conforme(s)</p>
    <ol class="space-y-1">
      {#each n.itens as item, k (item.id + k)}
        <li class="t-cartao space-y-1" data-resposta={item.resposta}>
          <span class="flex items-start justify-between gap-2">
            <span class="t-texto">{k + 1}. {item.texto}</span>
            <span class="shrink-0 rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA[RESPOSTA[item.resposta][1]]}">{RESPOSTA[item.resposta][0]}</span>
          </span>
          {#if item.valor}<span class="block t-legenda text-texto-2">{valorParaLer(item, item.valor)}</span>{/if}
          {#if item.observacao}<span class="block t-legenda text-texto-3">{item.observacao}</span>{/if}
        </li>
      {/each}
    </ol>
    {#if n.fora_do_checklist?.length}
      <h2 class="font-semibold">Pendências fora do checklist</h2>
      {#each n.fora_do_checklist as p, k (k)}<p class="t-cartao t-texto">{textoDaPendencia(p)}</p>{/each}
    {/if}
    {#if n.observacoes}<h2 class="font-semibold">Observações</h2><p class="t-cartao t-texto whitespace-pre-line">{n.observacoes}</p>{/if}
    {#if n.assinaturas?.length}
      <h2 class="font-semibold">Assinaturas</h2>
      {#each n.assinaturas as a (a.papel)}<p class="t-legenda text-texto-2">{a.papel}: {a.nome}</p>{/each}
    {/if}
  </section>
{:else}
  <p class="t-legenda text-texto-3">Inspeção fora do celular.</p>
{/if}
