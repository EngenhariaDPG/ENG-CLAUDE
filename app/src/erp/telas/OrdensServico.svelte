<script lang="ts">
  // Ordens de serviço: a agenda das pendentes (até hoje, até 7 dias ou todas), as concluídas e as
  // canceladas, com busca. "Gerar as do período" cria agora as OS do cronograma dos contratos (o
  // programa também faz isso sozinho uma vez por dia).
  import { criar } from '../criar.svelte';
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { ResumoOs } from '../gerado/api';
  import { data as dataBr, hojeISO, moeda, somarDias } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { ORIGENS, STATUS } from './os/comum';

  let lista = $state<ResumoOs[] | null>(null);
  let busca = $state('');
  let status = $state('pendentes');
  let prazo = $state<'hoje' | 'semana' | 'todas'>('semana');

  /** Carrega todas (a busca vai ao servidor); as abas e o prazo filtram aqui, para as contagens. */
  async function carregar() {
    try {
      lista = await chamar('os_listar', { busca, status: '', ate: null });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  async function gerar() {
    const g = await executar('os_gerar', {});
    if (!g) return;
    toast.ok(g.criadas ? `${g.criadas} ${g.criadas === 1 ? 'OS nova' : 'OS novas'} dos contratos` : 'Nenhuma OS nova: o cronograma está em dia');
    carregar();
  }
  /** "A fazer" são as abertas e as em execução (como o servidor entende `pendentes`), até o prazo escolhido. */
  const ate = $derived(prazo === 'todas' ? null : prazo === 'hoje' ? hojeISO() : somarDias(hojeISO(), 7));
  const naAba = (o: ResumoOs, aba: string) =>
    aba === 'pendentes'
      ? (o.status === 'aberta' || o.status === 'em_execucao') && (!ate || (!!o.data_prevista && o.data_prevista <= ate))
      : !aba || o.status === aba;
  const ROTULOS: [string, string][] = [['pendentes', 'A fazer'], ['concluida', 'Concluídas'], ['cancelada', 'Canceladas'], ['', 'Todas']];
  const abas = $derived(ROTULOS.map(([id, rotulo]) => ({ id, rotulo, contagem: (lista ?? []).filter((o) => naAba(o, id)).length })));
  const vistos = $derived((lista ?? []).filter((o) => naAba(o, status)));
</script>

<MoldeLista titulo="Ordens de serviço" explicacao="O trabalho de campo: as visitas a fazer, as feitas e o que falta faturar. A linha abre a OS."
  bind:busca dicaBusca="Buscar por código, título ou cliente" onbuscar={carregar} {abas} bind:aba={status}>
  {#snippet outras()}<button class="btn" onclick={gerar} title="Cria as OS dos contratos recorrentes até 30 dias à frente">Gerar as do período</button>{/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => criar('os')}>Nova OS</button>{/snippet}
  {#snippet resumo()}
    {#if status === 'pendentes'}
      <span class="inline-flex gap-1" role="group" aria-label="Até quando">
        {#each [['hoje', 'Até hoje'], ['semana', 'Próximos 7 dias'], ['todas', 'Todas']] as [v, r] (v)}
          <button class="btn btn-sm {prazo === v ? 'btn-escolhido' : ''}" aria-pressed={prazo === v} onclick={() => (prazo = v as typeof prazo)}>{r}</button>
        {/each}
      </span>
    {/if}
  {/snippet}
    {#if !lista}
      <Carregando />
    {:else if !vistos.length}
      <Vazio titulo={busca || status !== 'pendentes' ? 'Nada encontrado' : 'Nada a fazer neste período'}
        texto={busca || status !== 'pendentes' ? '' : 'As OS dos contratos recorrentes aparecem sozinhas; um chamado do cliente vira uma OS nova.'}>
        {#snippet acao()}{#if !busca && status === 'pendentes'}<button class="btn" onclick={() => criar('os')}>Nova OS</button>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Quando</th><th>Código</th><th>Título</th><th>Cliente</th><th>Quem vai</th><th class="text-right">A faturar</th><th>Status</th></tr></thead>
          <tbody>
            {#each vistos as o (o.id)}
              <tr class="clicavel" onclick={() => ir(`/os/${o.id}`)}>
                <td class="t-legenda whitespace-nowrap {o.atrasada ? 'text-alerta' : ''}">{o.data_prevista ? dataBr(o.data_prevista) : 'sem data'}{o.hora_prevista ? ` ${o.hora_prevista}` : ''}</td>
                <td class="font-mono t-legenda whitespace-nowrap">{o.codigo}</td>
                <td class="font-medium">{o.titulo}<span class="ml-1 t-legenda font-normal text-texto-3">{o.contrato_codigo ?? ORIGENS[o.origem]}</span></td>
                <td class="t-legenda">{o.parceiro_nome}</td>
                <td class="t-legenda">{o.responsavel ?? ''}</td>
                <td class="num text-right">{o.valor_a_faturar ? moeda(o.valor_a_faturar) : ''}</td>
                <td class="whitespace-nowrap"><Badge texto={STATUS[o.status][0]} tom={STATUS[o.status][1]} />{#if o.atrasada}<Badge texto="atrasada" tom="amarelo" />{/if}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
</MoldeLista>
