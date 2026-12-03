<script lang="ts">
  // O laudo técnico de uma inspeção (fase 12, F12-R01 e F12-R03): a conclusão (apto, apto com restrição, inapto), o
  // parecer e as recomendações, com a prévia em PDF ao lado. O laudo novo começa pela sugestão da inspeção (sem
  // pendência aberta, apto; com pendência, apto com restrição e uma recomendação por pendência). "Emitir o laudo"
  // grava e põe o PDF nos documentos do cliente; emitir de novo cria a revisão nova do mesmo documento.
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { ConclusaoLaudo, DadosLaudo, LaudoDaInspecao } from '../gerado/api';
  import { paraErro } from '$lib/canal';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import CabecalhoFicha from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import { CONCLUSAO } from './equipamentos/comum';
  import { mover, tirar } from './equipamentos/modelos/comum';

  let { inspecao }: { inspecao: number } = $props();
  let tela = $state<LaudoDaInspecao | null>(null);
  let dados = $state<DadosLaudo | null>(null);
  let emitindo = $state(false);
  // a prévia: o endereço do PDF (blob) ou o motivo de não sair
  let previa = $state<string | null>(null);
  let motivo = $state<string | null>(null);

  async function carregar() {
    try {
      tela = await chamar('equipamento_laudo_da_inspecao', { inspecao_id: inspecao });
      // o laudo emitido abre como está; o novo começa pela sugestão (F12-R03)
      dados = structuredClone($state.snapshot(tela.laudo?.dados ?? tela.sugestao));
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  // a prévia meio segundo depois da última mudança
  let espera: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const atual = dados ? JSON.stringify(dados) : null;
    clearTimeout(espera);
    if (atual) espera = setTimeout(() => gerarPrevia(atual), 500);
  });
  async function gerarPrevia(json: string) {
    try {
      const url = await chamar('equipamento_laudo_previa', { inspecao_id: inspecao, dados: JSON.parse(json) });
      const blob = await (await fetch(url)).blob();
      if (previa) URL.revokeObjectURL(previa);
      previa = URL.createObjectURL(blob);
      motivo = null;
    } catch (e) {
      motivo = paraErro(e).message;
    }
  }
  onDestroy(() => {
    clearTimeout(espera);
    if (previa) URL.revokeObjectURL(previa);
  });

  const mudou = $derived(!!dados && !!tela && JSON.stringify(dados) !== JSON.stringify(tela.laudo?.dados ?? null));
  function usarSugestao() {
    if (tela) dados = structuredClone($state.snapshot(tela.sugestao));
  }
  async function emitir() {
    if (!dados || !tela) return;
    emitindo = true;
    const l = await executar('equipamento_laudo_emitir', { inspecao_id: inspecao, dados }, tela.laudo ? 'Laudo emitido de novo' : 'Laudo emitido');
    emitindo = false;
    if (l) await carregar();
  }
</script>

<div class="w-full space-y-4 px-6 py-5">
  {#if !tela || !dados}
    <Carregando />
  {:else}
    {@const i = tela.inspecao}
    <CabecalhoFicha caminho={[{ rotulo: 'Equipamentos', href: '#/equipamentos' }, { rotulo: 'Equipamento', href: `#/equipamentos/${i.equipamento_id}` }, { rotulo: 'Laudo técnico' }]}
      codigo={tela.laudo?.codigo} titulo={tela.laudo ? 'Laudo técnico' : 'Laudo técnico novo'}
      situacao={tela.laudo ? { texto: CONCLUSAO[tela.laudo.dados.conclusao][0], tom: CONCLUSAO[tela.laudo.dados.conclusao][1] } : undefined}>
      {#snippet detalhe()}
        <span>Inspeção {i.codigo} de {dataBr(i.data)} · {i.obra_nome}</span>
        {#if tela?.modelo}<span> · modelo {tela.modelo}</span>{/if}
        {#if tela?.laudo}<span> · emitido em {dataBr(tela.laudo.emitido_em)} ({tela.laudo.emissoes}ª emissão)</span>{/if}
      {/snippet}
      {#snippet botoes()}
        {#if tela?.laudo?.documento_id}<button class="btn" onclick={() => ir(`/documentos/${tela?.laudo?.documento_id}`)} data-abrir-pdf>Abrir o PDF</button>{/if}
        <button class="btn btn-primario" disabled={emitindo || (!!tela?.laudo && !mudou)} onclick={emitir} data-emitir-laudo>
          {emitindo ? 'Emitindo…' : tela?.laudo ? 'Emitir de novo' : 'Emitir o laudo'}
        </button>
      {/snippet}
    </CabecalhoFicha>

    {#if i.arquivada}<p class="t-legenda text-perigo">Inspeção arquivada: desarquive para emitir o laudo.</p>{/if}

    <div class="grid gap-4 xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
      <div class="space-y-4">
        <section class="t-cartao space-y-3" data-conclusao>
          <div class="flex items-center justify-between">
            <h2 class="font-semibold">Conclusão</h2>
            <button class="btn btn-fantasma t-legenda" onclick={usarSugestao}>Usar a sugestão da inspeção</button>
          </div>
          <p class="t-legenda text-texto-2">
            A inspeção teve {i.conformes} conformes e {i.nao_conformes} não conformes. Sugestão: <strong>{CONCLUSAO[tela.sugestao.conclusao][0]}</strong>.
          </p>
          <div class="grid grid-cols-3 gap-2">
            {#each Object.entries(CONCLUSAO) as [c, [rotulo, tom]] (c)}
              <button class="btn justify-center whitespace-nowrap" class:font-semibold={dados.conclusao === c} aria-pressed={dados.conclusao === c}
                onclick={() => dados && (dados.conclusao = c as ConclusaoLaudo)} data-conclusao-opcao={c}>
                {#if dados.conclusao === c}<Badge texto={rotulo} {tom} />{:else}{rotulo}{/if}
              </button>
            {/each}
          </div>
          <Campo rotulo="Parecer" dica="O que o laudo diz sobre o equipamento">
            <textarea class="input min-h-28" bind:value={dados.parecer} maxlength="4000" data-parecer></textarea>
          </Campo>
        </section>

        <section class="t-cartao space-y-2" data-recomendacoes>
          <h2 class="font-semibold">Recomendações</h2>
          {#each dados.recomendacoes as _, k (k)}
            <div class="flex items-center gap-2">
              <span class="w-6 t-legenda text-texto-3">{k + 1}.</span>
              <input class="input flex-1" bind:value={dados.recomendacoes[k]} maxlength="500" aria-label="Recomendação {k + 1}" />
              <button class="btn btn-fantasma" aria-label="Subir" disabled={k === 0} onclick={() => dados && (dados.recomendacoes = mover(dados.recomendacoes, k, -1))}>↑</button>
              <button class="btn btn-fantasma text-perigo" onclick={() => dados && (dados.recomendacoes = tirar(dados.recomendacoes, k))}>Tirar</button>
            </div>
          {/each}
          {#if !dados.recomendacoes.length}<p class="t-legenda text-texto-3">Nenhuma recomendação.</p>{/if}
          <button class="btn" onclick={() => dados && (dados.recomendacoes = [...dados.recomendacoes, ''])} data-acrescentar-recomendacao>Acrescentar recomendação</button>
        </section>
      </div>

      <section class="t-cartao space-y-2 xl:sticky xl:top-4 xl:self-start" data-previa>
        <div class="flex items-center justify-between">
          <h2 class="font-semibold">Prévia</h2>
          <span class="t-legenda text-texto-3">{tela.modelo ? `Laudo do modelo ${tela.modelo}` : 'Laudo padrão'}</span>
        </div>
        {#if motivo}<p class="t-legenda text-alerta" data-motivo-previa>{motivo}</p>{/if}
        {#if previa}
          <iframe src={previa} title="Prévia do laudo" class="h-[80vh] w-full rounded-[2px] border border-borda bg-white"></iframe>
        {:else if !motivo}
          <Carregando />
        {/if}
      </section>
    </div>
  {/if}
</div>
