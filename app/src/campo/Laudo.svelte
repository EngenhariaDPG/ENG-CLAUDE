<script lang="ts">
  // O laudo técnico de uma inspeção no celular (fase 16, F16-R02), como no ERP: a conclusão (apto, apto com restrição,
  // inapto), o parecer e as recomendações. O laudo novo começa pela sugestão da inspeção; o que já existe abre como
  // está. "Guardar" põe a mudança `laudo` na fila (a que ainda não foi enviada é trocada); o ERP dá o número LAU na
  // importação. O PDF sai no celular, com o número provisório até lá.
  import type { ConclusaoLaudo, DadosLaudo } from '../erp/gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import { toast } from '$lib/toast.svelte';
  import { CONCLUSAO } from '../erp/telas/equipamentos/comum';
  import { listarInspecoes } from './inspecoes';
  import { laudoInicial, laudoNaFila, mudancaDoLaudo, sugerirLaudo } from './laudo';
  import { compartilhar, gerarPdf, textoDoErro } from './nativo';
  import { campo, corrigirNaFila, equipamento, mudar } from './nucleo.svelte';
  import { abertasDoRelatorio, montarLaudo, montarRelatorio, type RelatorioCampo } from './relatorio';

  let { uuid }: { uuid: string } = $props();
  const i = $derived(listarInspecoes(campo.dados, campo.fila, campo.mudancas).find((x) => x.uuid === uuid));
  const e = $derived(i ? equipamento(i.equipamento_id) : undefined);

  // o relatório da inspeção (a base do PDF e das pendências abertas) e o formulário
  let relatorio = $state<RelatorioCampo | null>(null);
  let abertas = $state<string[]>([]);
  let dados = $state<DadosLaudo | null>(null);
  let numero = $state('');
  let ocupado = $state(false);

  $effect(() => {
    if (!i || !e || relatorio) return;
    montarRelatorio({ nova: i.nova }, i.codigo)
      .then((r) => {
        relatorio = r;
        abertas = abertasDoRelatorio(r);
        ({ dados, numero } = laudoInicial(campo.dados, campo.mudancas, uuid, abertas));
      })
      .catch((x) => toast.erro(textoDoErro(x)));
  });

  const naFila = $derived(laudoNaFila(campo.mudancas, uuid));

  /** Guarda o laudo no celular: troca o que ainda não foi enviado; senão, uma mudança nova (nova emissão no ERP). */
  async function guardar() {
    if (!dados || !i) return;
    ocupado = true;
    try {
      const m = mudancaDoLaudo(i.equipamento_id, uuid, $state.snapshot(dados) as DadosLaudo);
      if (!(naFila && (await corrigirNaFila(naFila.uuid, m)))) await mudar(m);
      toast.ok('Laudo guardado no celular: vai para o ERP na sincronia');
    } catch (x) {
      toast.erro(textoDoErro(x));
    } finally {
      ocupado = false;
    }
  }

  /** O PDF do laudo feito no celular e o compartilhar do Android. */
  async function pdf() {
    if (!dados || !relatorio || !i) return;
    ocupado = true;
    try {
      const r = await montarLaudo($state.snapshot(relatorio) as RelatorioCampo, i.nova.modelo_id, numero, $state.snapshot(dados) as DadosLaudo);
      await compartilhar(await gerarPdf(`laudo-${i.codigo ?? i.data}-${i.equipamento_id}.pdf`, r), 'application/pdf', 'Laudo técnico');
    } catch (x) {
      toast.erro(textoDoErro(x));
    } finally {
      ocupado = false;
    }
  }
</script>

{#if i && e && dados}
  {@const sugestao = sugerirLaudo(abertas)}
  <section class="space-y-3" data-laudo={uuid}>
    <div>
      <h1 class="t-pagina font-semibold">{e.resumo.identificacao}</h1>
      <p class="t-legenda text-texto-2">Inspeção {i.codigo ?? '(a enviar)'} de {dataBr(i.data)}{e.obra ? ` · ${e.obra.nome}` : ''}</p>
      <p class="t-legenda text-texto-3" data-numero-laudo>Laudo {numero}{naFila && !naFila.enviada ? ' · guardado no celular, a enviar' : naFila ? ' · esperando a importação no ERP' : ''}</p>
    </div>

    <div class="t-cartao space-y-2" data-conclusao>
      <div class="flex items-center justify-between gap-2">
        <h2 class="font-semibold">Conclusão</h2>
        <button class="btn btn-fantasma t-legenda" onclick={() => (dados = structuredClone(sugestao))} data-usar-sugestao>Usar a sugestão</button>
      </div>
      <p class="t-legenda text-texto-2">{abertas.length} pendência(s) aberta(s) depois da inspeção. Sugestão: <strong>{CONCLUSAO[sugestao.conclusao][0]}</strong>.</p>
      <div class="grid grid-cols-1 gap-2">
        {#each Object.entries(CONCLUSAO) as [c, [rotulo, tom]] (c)}
          <button class="btn min-h-11 justify-center" class:font-semibold={dados.conclusao === c} aria-pressed={dados.conclusao === c}
            onclick={() => dados && (dados.conclusao = c as ConclusaoLaudo)} data-conclusao-opcao={c}>
            {#if dados.conclusao === c}<span class="rounded-[2px] border px-1.5 {CLASSE_ETIQUETA[tom]}">{rotulo}</span>{:else}{rotulo}{/if}
          </button>
        {/each}
      </div>
      <label class="block t-legenda text-texto-2">Parecer
        <textarea class="input mt-1 w-full" rows="4" maxlength="4000" bind:value={dados.parecer} data-parecer></textarea></label>
    </div>

    <div class="t-cartao space-y-2" data-recomendacoes>
      <h2 class="font-semibold">Recomendações</h2>
      {#each dados.recomendacoes as _, k (k)}
        <div class="flex items-center gap-2">
          <span class="w-5 t-legenda text-texto-3">{k + 1}.</span>
          <input class="input min-w-0 flex-1" maxlength="500" bind:value={dados.recomendacoes[k]} aria-label="Recomendação {k + 1}" data-recomendacao={k} />
          <button class="btn min-h-11 text-perigo" onclick={() => dados && (dados.recomendacoes = dados.recomendacoes.filter((_, x) => x !== k))}>Tirar</button>
        </div>
      {/each}
      {#if !dados.recomendacoes.length}<p class="t-legenda text-texto-3">Nenhuma recomendação.</p>{/if}
      <button class="btn min-h-11 w-full justify-center" onclick={() => dados && (dados.recomendacoes = [...dados.recomendacoes, ''])} data-acrescentar-recomendacao>Acrescentar recomendação</button>
    </div>

    <button class="btn btn-primario min-h-12 w-full justify-center" disabled={ocupado} onclick={guardar} data-guardar-laudo>Guardar o laudo no celular</button>
    <button class="btn min-h-11 w-full justify-center" disabled={ocupado} onclick={pdf} data-pdf-laudo>Laudo em PDF e compartilhar</button>
    <p class="t-legenda text-texto-3">O número LAU vem do ERP na importação. Até lá, o PDF sai com o número provisório.</p>
  </section>
{:else if !i}
  <p class="t-legenda text-texto-3">Inspeção fora do celular.</p>
{/if}
