<script lang="ts">
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { executar } from '$lib/api';
  import { data, relativo, rotulo, somarDias, hojeISO, TIPOS_TAREFA } from '$lib/formato';
  import type { Tarefa } from '$lib/tipos';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Questionario from './Questionario.svelte';
  import MensagemTarefa from './MensagemTarefa.svelte';
  import { TAREFAS_COM_MENSAGEM } from '$lib/formato';

  let {
    tarefas,
    onmudou,
    vazio = 'Nada aqui.',
    compacto = false,
  }: { tarefas: Tarefa[]; onmudou?: () => void; vazio?: string; compacto?: boolean } = $props();

  let concluindo = $state<Tarefa | null>(null);
  let modalConcluir = $state(false);
  let modalAdiar = $state(false);
  let resultado = $state('');
  let adiando = $state<Tarefa | null>(null);
  let novaData = $state('');
  let questionario = $state(false);
  let mensagem = $state(false);
  let tarefaMsg = $state<Tarefa | null>(null);


  /** Link para onde a tarefa é resolvida (tarefas antigas de OS, contas e contratos caem na empresa: ADR 0025). */
  function link(t: Tarefa): string | null {
    switch (t.origem_tipo) {
      case 'proposta':
        return `#/propostas/${t.origem_id}`;
      case 'campanha':
        return `#/campanhas/${t.origem_id}`;
      case 'lead':
        return `#/leads/${t.lead_id ?? t.origem_id}`;
      case 'email':
        return '#/email';
    }
    if (t.tipo === 'revisao_comercial') return '#/vendas';
    if (t.oportunidade_id) return `#/oportunidades/${t.oportunidade_id}`;
    if (t.empresa_id) return `#/empresas/${t.empresa_id}`;
    return null;
  }

  function abrirConcluir(t: Tarefa) {
    if (t.tipo === 'questionario_uso') {
      questionario = true;
      return;
    }
    concluindo = t;
    resultado = '';
    modalConcluir = true;
  }
  async function concluir() {
    if (!concluindo) return;
    if (await executar('tarefa_concluir', { id: concluindo.id, resultado: resultado || null }, 'Tarefa concluída')) {
      modalConcluir = false;
      onmudou?.();
    }
  }
  const formConcluir = new Formulario(concluir);
  async function adiar(t: Tarefa, dias?: number) {
    const d = dias ? somarDias(hojeISO(), dias) : null;
    if (await executar('tarefa_adiar', { id: t.id, data: d }, 'Tarefa adiada')) onmudou?.();
  }
  async function adiarPara() {
    if (!adiando || !novaData) return;
    if (await executar('tarefa_adiar', { id: adiando.id, data: novaData }, 'Tarefa adiada')) {
      modalAdiar = false;
      onmudou?.();
    }
  }
  const formAdiarPara = new Formulario(adiarPara);
  async function descartar(t: Tarefa) {
    if (await executar('tarefa_descartar', { id: t.id, motivo: 'Descartada pelo engenheiro' }, 'Tarefa descartada')) onmudou?.();
  }
</script>

{#if !tarefas.length}
  <p class="px-4 py-6 text-center text-[13px] text-texto-3">{vazio}</p>
{:else}
  <ul class="divide-y divide-borda">
    {#each tarefas as t (t.id)}
      {@const l = link(t)}
      <li class="group flex items-start gap-3 px-4 py-2.5">
        {#if t.estado === 'pendente'}
          <button class="mt-0.5 h-4 w-4 shrink-0 rounded border border-borda-forte hover:border-ok hover:bg-ok-suave" title="Concluir" aria-label="Concluir {t.titulo}" onclick={() => abrirConcluir(t)}></button>
        {:else}
          <span class="mt-0.5 h-4 w-4 shrink-0 text-center text-[12px] {t.estado === 'concluida' ? 'text-ok' : 'text-texto-3'}">{t.estado === 'concluida' ? '✓' : '–'}</span>
        {/if}
        <div class="min-w-0 flex-1">
          <div class="flex flex-wrap items-center gap-1.5 text-[13px]">
            {#if t.prioridade === 1 && t.estado === 'pendente'}<Badge texto="urgente" tom="vermelho" />{/if}
            {#if l}<a class="hover:underline" href={l}>{t.titulo}</a>{:else}<span>{t.titulo}</span>{/if}
          </div>
          <div class="text-[11px] text-texto-3">
            {rotulo(TIPOS_TAREFA, t.tipo)}
            {#if t.empresa_nome} · <a class="link" href="#/empresas/{t.empresa_id}">{t.empresa_nome}</a>{/if}
            {#if t.oportunidade_codigo} · <a class="link" href="#/oportunidades/{t.oportunidade_id}">{t.oportunidade_codigo}</a>{/if}
            · <span class={t.estado === 'pendente' && relativo(t.data).startsWith('há') ? 'text-perigo' : ''}>{data(t.data)}{t.estado === 'pendente' ? ` (${relativo(t.data)})` : ''}</span>
            {#if t.adiamentos >= 3 && t.estado === 'pendente'}<span class="text-alerta"> · adiada {t.adiamentos}x: resolva ou descarte</span>{/if}
          </div>
          {#if t.descricao && !compacto}<p class="mt-0.5 whitespace-pre-line text-[12px] text-texto-2">{t.descricao}</p>{/if}
          {#if t.resultado}<p class="mt-0.5 text-[12px] text-texto-2">→ {t.resultado}</p>{/if}
        </div>
        {#if t.estado === 'pendente'}
          <div class="flex shrink-0 gap-1 opacity-60 group-hover:opacity-100">
            {#if TAREFAS_COM_MENSAGEM.includes(t.tipo)}
              <button class="btn btn-sm" title="Abrir a mensagem pronta" onclick={() => { tarefaMsg = t; mensagem = true; }}>Mensagem</button>
            {:else if t.tipo === 'ligar_lead' && t.lead_id}
              <a class="btn btn-sm" title="Abrir o roteiro da ligação" href="#/leads/{t.lead_id}?ligar=1&tarefa={t.id}">Roteiro</a>
            {/if}
            <button class="btn btn-fantasma btn-sm" title="Adiar para o próximo dia útil" onclick={() => adiar(t)}>Amanhã</button>
            <button class="btn btn-fantasma btn-sm" title="Escolher data" onclick={() => { adiando = t; novaData = somarDias(hojeISO(), 7); modalAdiar = true; }}>Adiar…</button>
            {#if !compacto}<button class="btn btn-fantasma btn-sm" title="Descartar" aria-label="Descartar" onclick={() => descartar(t)}>✕</button>{/if}
          </div>
        {/if}
      </li>
    {/each}
  </ul>
{/if}

<FormModal bind:aberto={modalConcluir} titulo="Concluir tarefa" form={formConcluir} rotulo="Concluir" classe="">
  {#if concluindo}
    <p class="mb-3 text-[13px]">{concluindo.titulo}</p>
    <Campo rotulo="O que aconteceu? (opcional)" dica={concluindo.empresa_id ? 'Fica no histórico da empresa' : undefined}>
      <textarea class="input min-h-20" bind:value={resultado} placeholder="Ex.: Cliente pediu para retornar em novembro"></textarea>
    </Campo>
  {/if}
</FormModal>

<FormModal bind:aberto={modalAdiar} titulo="Adiar tarefa" largura="max-w-sm" form={formAdiarPara} rotulo="Adiar" classe="">
  <Campo rotulo="Nova data"><input class="input" type="date" bind:value={novaData} min={somarDias(hojeISO(), 1)} /></Campo>
  <div class="mt-2 flex gap-1">
    {#each [[3, '3 dias'], [7, '1 semana'], [30, '1 mês']] as [n, r] (n)}
      <button type="button" class="btn btn-sm" onclick={() => (novaData = somarDias(hojeISO(), Number(n)))}>{r}</button>
    {/each}
  </div>
</FormModal>

<Questionario bind:aberto={questionario} onsalvo={() => onmudou?.()} />
<MensagemTarefa bind:aberto={mensagem} tarefa={tarefaMsg} {onmudou} />
