<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar } from '$lib/api';
  import type { StatusFila } from '$lib/tipos';
  import { duracao, inteiro } from '$lib/formato';

  let { onmudou }: { onmudou?: () => void } = $props();
  let s = $state<StatusFila | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let ultimoLead: number | null = null;
  let ultimosProcessados = 0;

  async function carregar() {
    clearTimeout(timer);
    try {
      s = await chamar('fila_status');
      if (s.lead_id !== ultimoLead || s.processados !== ultimosProcessados) {
        ultimoLead = s.lead_id;
        ultimosProcessados = s.processados;
        onmudou?.();
      }
    } catch {
      /* fila indisponível: tenta de novo */
    }
    timer = setTimeout(carregar, 3000);
  }
  onMount(() => {
    // no navegador (eng serve) a fila já liga junto; garante que esteja rodando
    chamar('fila_ligar').catch(() => {});
    carregar();
  });
  onDestroy(() => clearTimeout(timer));

  let mexendo = $state(false);
  async function pausar(pausada: boolean) {
    mexendo = true;
    if (await executar('fila_pausar', { pausada }, pausada ? 'Fila pausada' : 'Fila retomada')) await carregar();
    mexendo = false;
  }

  const cor: Record<string, string> = {
    trabalhando: 'bg-acento animate-pulse',
    aguardando: 'bg-ok',
    pausada: 'bg-alerta',
    sem_ia: 'bg-perigo',
    sem_banco: 'bg-perigo',
    parada: 'bg-texto-3',
  };
</script>

{#if s}
  <div class="card flex flex-wrap items-center gap-x-4 gap-y-1 px-4 py-2.5 text-[13px]">
    <span class="inline-block h-2 w-2 shrink-0 rounded-full {cor[s.situacao] ?? 'bg-texto-3'}"></span>
    {#if s.situacao === 'trabalhando'}
      <span class="min-w-0 flex-1 truncate">
        <b>{s.lead_nome}</b> — {s.passo ?? 'processando'}
        {#if s.lead_id}<a class="link ml-1 text-[12px]" href="#/leads/{s.lead_id}">ver</a>{/if}
      </span>
    {:else if s.situacao === 'sem_ia'}
      <span class="flex-1">{s.mensagem} <a class="link" href="#/config?secao=ia">Ir para IA local</a></span>
    {:else if s.situacao === 'pausada'}
      <span class="flex-1">Fila pausada: nenhuma campanha está sendo pesquisada.</span>
      <button class="btn btn-sm btn-primario" disabled={mexendo} onclick={() => pausar(false)}>Retomar a fila</button>
    {:else}
      <span class="flex-1 text-texto-2">{s.situacao === 'aguardando' ? 'Fila em dia' : s.mensagem ?? 'Fila parada'}</span>
    {/if}
    {#if s.buscador}
      <span class="text-[12px] text-texto-3" title="Buscador em uso nesta sessão">Busca: {s.buscador}</span>
    {/if}
    {#if s.situacao === 'trabalhando' || s.situacao === 'aguardando'}
      <button class="btn btn-fantasma btn-sm" disabled={mexendo} title="Para a pesquisa de todas as campanhas até você retomar" onclick={() => pausar(true)}>Pausar a fila</button>
    {/if}
    <span class="text-[12px] text-texto-2"><b class="text-texto tabular-nums">{inteiro(s.pendentes)}</b> na fila</span>
    {#if s.segundos_por_lead && s.pendentes}
      <span class="text-[12px] text-texto-3" title="Estimativa pela média desta sessão">≈ {duracao(s.segundos_por_lead)}/lead · termina em ~{duracao(s.segundos_por_lead * s.pendentes)}</span>
    {/if}
  </div>
{/if}
