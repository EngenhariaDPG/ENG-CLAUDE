<script lang="ts">
  // A ficha da obra (janela): o que o CNO diz dela e as marcações do Denys. "Salvar" grava a visita (com a data e a
  // anotação) e o interesse ou o descarte (com o motivo). Daqui também: pôr na rota, ver no mapa, abrir no Google
  // Maps e acertar o ponto (quando o endereço não foi achado e a obra está no centro da cidade).
  import Modal from '$lib/ui/Modal.svelte';
  import { cep, cnpj, data, hojeISO } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import { abrirLink, chamar, tratarErro } from './api';
  import type { Interesse, Obra } from './gerado/api';
  import { NOME_ESTADO, NOME_SITUACAO, area, estadoDa, linkDaObra } from './obras';

  let {
    obra = $bindable(null),
    selecionada = false,
    onmudou,
    onrota,
    onmapa,
    onacertar,
  }: {
    obra: Obra | null;
    selecionada?: boolean;
    onmudou?: (o: Obra) => void;
    onrota?: (o: Obra) => void;
    onmapa?: (o: Obra) => void;
    onacertar?: (o: Obra) => void;
  } = $props();

  let aberto = $state(false);
  let visitada = $state(false);
  let dataVisita = $state('');
  let anotacao = $state('');
  let interesse = $state<Interesse | ''>('');
  let motivo = $state('');
  let salvando = $state(false);

  // cada obra aberta enche o formulário com as marcações dela
  $effect(() => {
    if (!obra) return;
    aberto = true;
    visitada = obra.marcacao.visitada;
    dataVisita = obra.marcacao.data_visita ?? '';
    anotacao = obra.marcacao.anotacao ?? '';
    interesse = obra.marcacao.interesse ?? '';
    motivo = obra.marcacao.motivo ?? '';
  });
  $effect(() => {
    if (!aberto) obra = null;
  });

  async function salvar() {
    if (!obra) return;
    salvando = true;
    try {
      const o = await chamar('obra_marcar', {
        cno: obra.cno,
        marcacao: {
          visitada,
          data_visita: visitada ? dataVisita || hojeISO() : null,
          anotacao: anotacao || null,
          interesse: interesse || null,
          motivo: interesse === 'descartada' ? motivo || null : null,
        },
      });
      toast.ok('Marcações salvas');
      onmudou?.(o);
      aberto = false;
    } catch (e) {
      tratarErro(e);
    } finally {
      salvando = false;
    }
  }
</script>

{#if obra}
  <Modal bind:aberto titulo={obra.nome ?? 'Obra sem nome'} largura="max-w-3xl" onenviar={salvar}>
    <div class="space-y-4" data-ficha-obra={obra.cno}>
      <div class="flex flex-wrap items-center gap-2 t-legenda">
        <span class="rounded-[2px] border border-borda px-1.5 py-0.5 font-mono">CNO {obra.cno}</span>
        <span class="text-texto-2">{NOME_SITUACAO[obra.situacao]} · {NOME_ESTADO[estadoDa(obra)]}</span>
        {#if obra.sumiu}<span class="text-perigo">Saiu da base na última atualização</span>{/if}
      </div>
      <dl class="grid grid-cols-[10rem_1fr] gap-x-4 gap-y-1.5 t-texto">
        <dt class="text-texto-2">Responsável</dt>
        <dd>{obra.empresa ?? 'Pessoa física (o CNO não traz o nome)'}{#if obra.cnpj}<span class="text-texto-2">&nbsp;· {cnpj(obra.cnpj)}</span>{/if}{#if obra.qualificacao}<span class="text-texto-2">&nbsp;· {obra.qualificacao}</span>{/if}</dd>
        <dt class="text-texto-2">Endereço</dt>
        <dd>{obra.endereco ?? '—'}<br />{obra.municipio ?? ''}{obra.uf ? `/${obra.uf}` : ''}{obra.cep ? ` · CEP ${cep(obra.cep)}` : ''}</dd>
        <dt class="text-texto-2">Início</dt>
        <dd>{data(obra.data_inicio)}</dd>
        <dt class="text-texto-2">Área</dt>
        <dd>{area(obra)}</dd>
        {#if obra.cnaes.length}<dt class="text-texto-2">CNAE</dt><dd class="font-mono t-legenda">{obra.cnaes.join(', ')}</dd>{/if}
        <dt class="text-texto-2">No mapa</dt>
        <dd>{obra.lat == null ? 'Sem ponto' : obra.aproximado ? 'Centro da cidade (endereço não achado)' : 'Pelo endereço'}</dd>
      </dl>
      <div class="flex flex-wrap gap-2">
        <button class="btn" onclick={() => obra && onrota?.(obra)} data-por-na-rota>{selecionada ? 'Tirar da rota' : 'Pôr na rota'}</button>
        <button class="btn" onclick={() => { if (obra) { onmapa?.(obra); aberto = false; } }}>Ver no mapa</button>
        <button class="btn" onclick={() => obra && abrirLink(linkDaObra(obra))}>Abrir no Google Maps</button>
        <button class="btn btn-fantasma" onclick={() => { if (obra) { onacertar?.(obra); aberto = false; } }}>Acertar o ponto no mapa</button>
      </div>
      <fieldset class="space-y-3 rounded-[2px] border border-borda p-3">
        <legend class="px-1 t-legenda text-texto-2">Visita e interesse</legend>
        <div class="flex flex-wrap items-center gap-4">
          <label class="flex items-center gap-2 t-texto"><input type="checkbox" bind:checked={visitada} data-visitada /> Já visitei</label>
          {#if visitada}
            <label class="flex items-center gap-2 t-texto">Em <input class="input w-40" type="date" max={hojeISO()} bind:value={dataVisita} data-data-visita /></label>
          {/if}
        </div>
        <label class="block t-texto">
          <span class="rotulo">Anotação</span>
          <textarea class="input h-20 w-full" maxlength="2000" bind:value={anotacao} placeholder="Com quem falou, o que viu, o que ficou combinado" data-anotacao></textarea>
        </label>
        <div class="flex flex-wrap items-center gap-4 t-texto" role="radiogroup" aria-label="Interesse">
          <label class="flex items-center gap-2"><input type="radio" bind:group={interesse} value="" /> Ainda não sei</label>
          <label class="flex items-center gap-2"><input type="radio" bind:group={interesse} value="interesse" data-interesse /> Tenho interesse</label>
          <label class="flex items-center gap-2"><input type="radio" bind:group={interesse} value="descartada" data-descartar /> Descartar</label>
        </div>
        {#if interesse === 'descartada'}
          <label class="block t-texto"><span class="rotulo">Motivo do descarte</span>
            <input class="input w-full" maxlength="2000" bind:value={motivo} placeholder="Obra pequena, já tem fornecedor…" data-motivo /></label>
        {/if}
      </fieldset>
    </div>
    {#snippet rodape()}
      <button class="btn" onclick={() => (aberto = false)}>Fechar</button>
      <button class="btn btn-primario" disabled={salvando} onclick={salvar} data-salvar-marcacao>Salvar</button>
    {/snippet}
  </Modal>
{/if}
