<script lang="ts">
  // Ordens de serviço: a agenda das pendentes (até hoje, até 7 dias ou todas), as concluídas e as
  // canceladas, com busca. "Gerar as do período" cria agora as OS do cronograma dos contratos (o
  // programa também faz isso sozinho uma vez por dia).
  import { untrack } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { ResumoOs } from '../gerado/api';
  import { data as dataBr, hojeISO, moeda, somarDias } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { ORIGENS, STATUS } from './os/comum';

  let lista = $state<ResumoOs[] | null>(null);
  let busca = $state('');
  let status = $state('pendentes');
  let prazo = $state<'hoje' | 'semana' | 'todas'>('semana');
  let espera: ReturnType<typeof setTimeout> | undefined;

  async function carregar() {
    const ate = status !== 'pendentes' || prazo === 'todas' ? null : prazo === 'hoje' ? hojeISO() : somarDias(hojeISO(), 7);
    try {
      lista = await chamar('os_listar', { busca, status, ate });
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void status;
    void prazo;
    untrack(carregar);
  });
  async function gerar() {
    const g = await executar('os_gerar', {});
    if (!g) return;
    toast.ok(g.criadas ? `${g.criadas} ${g.criadas === 1 ? 'OS nova' : 'OS novas'} dos contratos` : 'Nenhuma OS nova: o cronograma está em dia');
    carregar();
  }
  const abas = [
    { id: 'pendentes', rotulo: 'A fazer' }, { id: 'concluida', rotulo: 'Concluídas' },
    { id: 'cancelada', rotulo: 'Canceladas' }, { id: '', rotulo: 'Todas' },
  ];
</script>

<div class="mx-auto max-w-6xl space-y-3 p-5">
  <div class="flex flex-wrap items-center gap-3">
    <h1 class="text-lg font-semibold">Ordens de serviço</h1>
    <div class="ml-auto flex items-center gap-2">
      <input class="input w-72" placeholder="Buscar por código, título ou cliente" bind:value={busca} oninput={() => { clearTimeout(espera); espera = setTimeout(carregar, 300); }} />
      <button class="btn" onclick={gerar} title="Cria as OS dos contratos recorrentes até 30 dias à frente">Gerar as do período</button>
      <a class="btn btn-primario" href="#/os/nova">Nova OS</a>
    </div>
  </div>
  <div class="flex flex-wrap items-end gap-3">
    <Abas {abas} bind:atual={status} />
    {#if status === 'pendentes'}
      <div class="ml-auto flex gap-1 pb-1 text-[12px]" role="group" aria-label="Até quando">
        {#each [['hoje', 'Até hoje'], ['semana', 'Próximos 7 dias'], ['todas', 'Todas']] as [v, r] (v)}
          <button class="btn btn-sm {prazo === v ? 'btn-primario' : ''}" onclick={() => (prazo = v as typeof prazo)}>{r}</button>
        {/each}
      </div>
    {/if}
  </div>
  <section class="card">
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      <Vazio titulo={busca || status !== 'pendentes' ? 'Nada encontrado' : 'Nada a fazer neste período'}
        texto={busca || status !== 'pendentes' ? '' : 'As OS dos contratos recorrentes aparecem sozinhas; um chamado do cliente vira uma OS nova.'}>
        {#snippet acao()}{#if !busca && status === 'pendentes'}<a class="btn btn-primario" href="#/os/nova">Nova OS</a>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Quando</th><th>Código</th><th>Título</th><th>Cliente</th><th>Quem vai</th><th class="text-right">A faturar</th><th>Status</th></tr></thead>
          <tbody>
            {#each lista as o (o.id)}
              <tr class="clicavel" onclick={() => ir(`/os/${o.id}`)}>
                <td class="text-[12px] whitespace-nowrap {o.atrasada ? 'text-alerta' : ''}">{o.data_prevista ? dataBr(o.data_prevista) : 'sem data'}{o.hora_prevista ? ` ${o.hora_prevista}` : ''}</td>
                <td class="font-mono text-[12px] whitespace-nowrap">{o.codigo}</td>
                <td class="font-medium">{o.titulo}<span class="ml-1 text-[11px] font-normal text-texto-3">{o.contrato_codigo ?? ORIGENS[o.origem]}</span></td>
                <td class="text-[12px]">{o.parceiro_nome}</td>
                <td class="text-[12px]">{o.responsavel ?? ''}</td>
                <td class="num text-right">{o.valor_a_faturar ? moeda(o.valor_a_faturar) : ''}</td>
                <td class="whitespace-nowrap"><Badge texto={STATUS[o.status][0]} tom={STATUS[o.status][1]} />{#if o.atrasada}<Badge texto="atrasada" tom="amarelo" />{/if}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
</div>
