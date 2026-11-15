<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { aoNovo } from '$lib/atalhos';
  import type { PainelHoje } from '$lib/tipos';
  import { dataHora, ESTAGIOS, moeda, moedaCurta, relativo, rotulo, TIPO_ATIVIDADE } from '$lib/formato';
  import Kpi from '$lib/ui/Kpi.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import ListaTarefas from '../../base/ListaTarefas.svelte';
  import PainelRadar from '../../prospeccao/PainelRadar.svelte';

  let p = $state<PainelHoje | null>(null);

  async function carregar() {
    try {
      p = await chamar('painel_hoje');
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  $effect(() => aoNovo(() => ir('/funil?novo=1')));

  async function concluir(id: number) {
    if (await executar('atividade_concluir', { id }, 'Atividade concluída')) carregar();
  }

  function saudacao() {
    const h = new Date().getHours();
    return h < 12 ? 'Bom dia' : h < 18 ? 'Boa tarde' : 'Boa noite';
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-5 flex items-end justify-between">
    <div>
      <h1 class="titulo-pagina">{saudacao()}</h1>
      <p class="sub">{p ? new Date(p.hoje + 'T12:00').toLocaleDateString('pt-BR', { weekday: 'long', day: 'numeric', month: 'long' }) : ''}</p>
    </div>
    <div class="flex gap-2">
      <button class="btn" onclick={() => ir('/empresas?novo=1')}>Nova empresa</button>
      <button class="btn btn-primario" onclick={() => ir('/funil?novo=1')}>Nova oportunidade</button>
    </div>
  </div>

  {#if !p}
    <Carregando />
  {:else}
    {#if p.propostas_expiradas_agora > 0}
      <div class="mb-4 rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-[13px] text-alerta">
        {p.propostas_expiradas_agora} proposta(s) passaram da validade e foram marcadas como expiradas. <a class="link" href="#/propostas">Ver propostas</a>
      </div>
    {/if}
    <div class="mb-5 grid grid-cols-2 gap-3 lg:grid-cols-4">
      <Kpi rotulo="Funil aberto" valor={moedaCurta(p.totais.funil_aberto)} detalhe="{p.totais.oportunidades_abertas} oportunidades · ponderado {moedaCurta(p.totais.funil_ponderado)}" onclick={() => ir('/funil')} />
      <Kpi rotulo="Retornos vencidos" valor={String(p.followups.length)} tom={p.followups.length ? 'perigo' : 'normal'} detalhe="oportunidades com o próximo passo para hoje ou antes" onclick={() => ir('/funil')} />
      <Kpi rotulo="Sem próximo passo" valor={String(p.sem_followup.length)} tom={p.sem_followup.length ? 'alerta' : 'normal'} detalhe="oportunidades abertas sem data" onclick={() => ir('/funil')} />
      <Kpi rotulo="E-mails para conferir" valor={String(p.emails_pendentes.length)} detalhe="respostas de clientes" onclick={() => ir('/email')} />
    </div>

    <PainelRadar />

    <div class="grid gap-4 lg:grid-cols-2">
      <section class="card">
        <div class="card-titulo">O que fazer hoje <a class="link text-xs font-normal" href="#/agenda">agenda completa</a></div>
        <div class="border-b border-borda px-4 py-2 text-[12px] text-texto-2">{p.agenda.resumo.join(' ')}</div>
        <ListaTarefas tarefas={[...p.agenda.atrasadas, ...p.agenda.de_hoje]} onmudou={carregar} compacto vazio="Nada pendente para hoje." />
        {#if p.atividades.length}
          <div class="border-t border-borda px-4 pt-2 text-[11px] font-semibold tracking-wider text-texto-3 uppercase">Atividades agendadas</div>
          <ul class="divide-y divide-borda">
            {#each p.atividades as a (a.id)}
              <li class="flex items-start gap-3 px-4 py-2.5">
                <button class="mt-0.5 h-4 w-4 shrink-0 rounded border border-borda-forte hover:border-ok hover:bg-ok-suave" title="Concluir" aria-label="Concluir" onclick={() => concluir(a.id)}></button>
                <div class="min-w-0 flex-1">
                  <div class="text-[13px]">{a.descricao}</div>
                  <div class="text-[11px] text-texto-3">
                    {rotulo(TIPO_ATIVIDADE, a.tipo)} · <a class="link" href="#/empresas/{a.empresa_id}">{a.empresa_nome}</a>
                    {#if a.oportunidade_id} · <a class="link" href="#/oportunidades/{a.oportunidade_id}">{a.oportunidade_codigo}</a>{/if}
                    · <span class={relativo(a.data).startsWith('há') ? 'text-perigo' : ''}>{dataHora(a.data)}</span>
                  </div>
                </div>
              </li>
            {/each}
          </ul>
        {/if}
      </section>

      <section class="card">
        <div class="card-titulo">Retornos vencidos <span class="font-normal text-texto-3">{p.followups.length}</span></div>
        {#if !p.followups.length}<p class="px-4 py-6 text-center text-[13px] text-texto-3">Nenhum retorno atrasado.</p>{/if}
        <ul class="divide-y divide-borda">
          {#each p.followups.slice(0, 8) as o (o.id)}
            <li>
              <a href="#/oportunidades/{o.id}" class="flex items-center gap-3 px-4 py-2.5 hover:bg-superficie-2">
                <span class="w-24 shrink-0 text-[12px] font-medium text-perigo tabular-nums">{relativo(o.proxima_atividade_em)}</span>
                <div class="min-w-0 flex-1">
                  <div class="truncate text-[13px]">{o.titulo}</div>
                  <div class="text-[11px] text-texto-3">{o.empresa_nome} · {rotulo(ESTAGIOS, o.estagio)}</div>
                </div>
                <span class="num text-[13px]">{moeda(o.valor_estimado)}</span>
              </a>
            </li>
          {/each}
        </ul>
      </section>

      <section class="card">
        <div class="card-titulo">E-mails de clientes para conferir <a class="link text-xs font-normal" href="#/email">e-mail</a></div>
        {#if !p.emails_pendentes.length}<p class="px-4 py-6 text-center text-[13px] text-texto-3">Nenhuma resposta esperando você.</p>{/if}
        <ul class="divide-y divide-borda">
          {#each p.emails_pendentes.slice(0, 8) as m (m.id)}
            <li>
              <a href="#/email" class="flex items-center gap-3 px-4 py-2.5 hover:bg-superficie-2">
                <div class="min-w-0 flex-1">
                  <div class="truncate text-[13px]">{m.assunto ?? '(sem assunto)'}</div>
                  <div class="truncate text-[11px] text-texto-3">{m.nome_de ?? m.de}{m.lead_nome ? ' · ' + m.lead_nome : ''}</div>
                </div>
                <span class="text-[11px] text-texto-3">{dataHora(m.recebido_em)}</span>
              </a>
            </li>
          {/each}
        </ul>
      </section>

      <section class="card">
        <div class="card-titulo">Oportunidades sem próximo passo <span class="font-normal text-texto-3">{p.sem_followup.length}</span></div>
        {#if !p.sem_followup.length}<p class="px-4 py-6 text-center text-[13px] text-texto-3">Todas as oportunidades têm follow-up agendado.</p>{/if}
        <ul class="divide-y divide-borda">
          {#each p.sem_followup.slice(0, 8) as o (o.id)}
            <li>
              <a href="#/oportunidades/{o.id}" class="flex items-center gap-3 px-4 py-2.5 hover:bg-superficie-2">
                <span class="h-2 w-2 shrink-0 rounded-full bg-perigo"></span>
                <div class="min-w-0 flex-1">
                  <div class="truncate text-[13px]">{o.titulo}</div>
                  <div class="text-[11px] text-texto-3">{o.empresa_nome} · {rotulo(ESTAGIOS, o.estagio)}</div>
                </div>
                <span class="num text-[13px]">{moeda(o.valor_estimado)}</span>
              </a>
            </li>
          {/each}
        </ul>
      </section>

    </div>
  {/if}
</div>
