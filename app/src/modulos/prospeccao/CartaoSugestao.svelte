<script lang="ts">
  // Uma oportunidade sugerida pelo Raio-X de oportunidades (2.12): de onde veio, para quem, por quê,
  // e os botões para virar oportunidade, tarefa ou ser descartada.
  import { abrirLink, executar } from '$lib/api';
  import { data, dataHora } from '$lib/formato';
  import type { SugestaoRadar } from '$lib/tipos';
  import Badge from '$lib/ui/Badge.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let { s, compacto = false, onmudou }: { s: SugestaoRadar; compacto?: boolean; onmudou?: () => void } = $props();
  let descartando = $state(false);
  const MOTIVOS = ['Não é serviço meu', 'Fora da minha região', 'Já sabia / já estou tratando', 'Notícia velha ou repetida', 'Não vale a pena'];

  async function aceitar(acao: 'oportunidade' | 'tarefa') {
    const r = await executar('radar_aceitar', { id: s.id, acao }, acao === 'oportunidade' ? 'Oportunidade criada no funil' : 'Tarefa criada na agenda');
    if (r) onmudou?.();
  }
  async function descartar(motivo: string) {
    descartando = false;
    if (await executar('radar_descartar', { id: s.id, motivo }, 'Descartada (não volta)')) onmudou?.();
  }
  const quem = $derived(s.empresa_nome ?? s.lead_nome);
  const link = $derived(s.empresa_id ? `#/empresas/${s.empresa_id}` : s.lead_id ? `#/leads/${s.lead_id}` : null);
</script>

<div class="flex gap-3 px-4 py-3">
  <div class="flex w-12 shrink-0 flex-col items-center gap-1 pt-0.5">
    <span class="font-mono text-[15px] font-semibold tabular-nums {s.aderencia >= 75 ? 'text-ok' : s.aderencia >= 55 ? 'text-acento' : 'text-texto-2'}">{s.aderencia}</span>
    <div class="h-1 w-10 rounded-full bg-superficie-2"><div class="h-1 rounded-full {s.aderencia >= 75 ? 'bg-ok' : 'bg-acento'}" style="width: {s.aderencia}%"></div></div>
  </div>
  <div class="min-w-0 flex-1">
    <div class="mb-0.5 flex flex-wrap items-center gap-1.5">
      <Badge texto={s.origem === 'noticia' ? 'Notícia' : 'Dados do Eng'} tom={s.origem === 'noticia' ? 'azul' : 'cinza'} />
      {#if s.feita_por === 'ia'}<Badge texto="IA" tom="amarelo" />{/if}
    </div>
    <div class="text-[13px] font-medium">{s.titulo}</div>
    {#if quem}
      <div class="text-[12px]">{#if link}<a class="link" href={link}>{quem}</a>{:else}{quem}{/if}{s.lead_id && !s.empresa_id ? ' (lead)' : ''}</div>
    {/if}
    <p class="mt-0.5 text-[12px] leading-snug text-texto-2 {compacto ? 'line-clamp-2' : ''}">{s.motivo}</p>
    {#if s.primeiro_passo && !compacto}<p class="mt-0.5 text-[12px] text-texto-3">Primeiro passo: {s.primeiro_passo}</p>{/if}
    {#if s.noticia_url}
      <button class="mt-1 inline-flex max-w-full items-center gap-1 text-left text-[11px] text-texto-3 hover:text-texto" onclick={() => abrirLink(s.noticia_url!)}>
        <Icone nome="externo" tamanho={11} /><span class="truncate">{s.noticia_veiculo ? `${s.noticia_veiculo}: ` : ''}{s.noticia_titulo}</span>{#if s.noticia_data}<span class="shrink-0"> · {data(s.noticia_data.slice(0, 10))}</span>{/if}
      </button>
    {/if}
    {#if s.situacao !== 'nova'}
      <div class="mt-1 text-[11px] text-texto-3">
        {s.situacao === 'aceita' ? (s.oportunidade_id ? 'Virou oportunidade' : 'Virou tarefa') : `Descartada${s.motivo_descarte ? `: ${s.motivo_descarte}` : ''}`} · {dataHora(s.criado_em)}
        {#if s.oportunidade_id} · <a class="link" href="#/oportunidades/{s.oportunidade_id}">abrir</a>{/if}
      </div>
    {/if}
  </div>
  {#if s.situacao === 'nova'}
    <div class="flex shrink-0 flex-col items-end gap-1">
      <div class="flex gap-1">
        <button class="btn btn-sm btn-primario" disabled={!s.empresa_id} title={s.empresa_id ? 'Cria a oportunidade no funil' : 'Sem empresa: crie uma tarefa (lead: converta na tela do lead)'} onclick={() => aceitar('oportunidade')}>Oportunidade</button>
        <button class="btn btn-sm" onclick={() => aceitar('tarefa')}>Tarefa</button>
        <button class="btn btn-sm" title="Descartar" onclick={() => (descartando = !descartando)}><Icone nome="x" tamanho={12} /></button>
      </div>
      {#if descartando}
        <div class="flex flex-col items-end gap-0.5 rounded-[2px] border border-borda bg-superficie p-1">
          {#each MOTIVOS as m (m)}<button class="rounded-[2px] px-2 py-0.5 text-[11px] text-texto-2 hover:bg-superficie-2 hover:text-texto" onclick={() => descartar(m)}>{m}</button>{/each}
        </div>
      {/if}
    </div>
  {/if}
</div>
