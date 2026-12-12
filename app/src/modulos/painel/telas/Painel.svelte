<script lang="ts">
  // O Hoje do Eng CRM. Desde a 2.43 (F4-R01 e F4-R02, docs/acabamento/fase-4.md), no molde do Hoje do
  // ERP: uma lista só do que precisa de você (`../hoje.ts`), a mais urgente no alto, cada linha com o
  // botão da tela que resolve; três números do mês, cada um abrindo a lista dele, sem repetir o que a
  // lista já conta; à direita, a agenda de hoje (para marcar como feito ali mesmo) e o Raio-X.
  // Fase 19 (F19-R01): abre nos blocos das áreas, com o ícone próprio e o número que pede ação (`../blocos.ts`).
  import { onMount } from 'svelte';
  import { executar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { aoNovo } from '$lib/atalhos';
  import { dataHora, inteiro, moedaCurta, rotulo, TIPO_ATIVIDADE } from '$lib/formato';
  import { COR_GRAVIDADE } from '$lib/pendencias';
  import Kpi from '$lib/ui/Kpi.svelte';
  import Blocos from '$lib/ui/Blocos.svelte';
  import { blocosDoCrm } from '../blocos';
  import Carregando from '$lib/ui/Carregando.svelte';
  import ListaTarefas from '../../base/ListaTarefas.svelte';
  import PainelRadar from '../../prospeccao/PainelRadar.svelte';
  import { carregarHojeCrm, pendenciasCrm, type DadosHojeCrm } from '../hoje';

  let d = $state<DadosHojeCrm | null>(null);

  async function carregar() {
    try {
      d = await carregarHojeCrm();
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  $effect(() => aoNovo(() => ir('/funil?novo=1')));

  /** A lista do Hoje: as tarefas ficam fora porque a agenda ao lado já as mostra (F4-R02). */
  const lista = $derived(d ? pendenciasCrm(d).filter((p) => !p.chave.startsWith('tarefas-')) : []);
  /** Os contatos que chegaram nos últimos 30 dias (soma dos canais). */
  const contatos = $derived(d ? d.entradas.canais.reduce((s, c) => s + c.entradas, 0) : 0);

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
      <p class="sub">{d ? new Date(d.hoje.hoje + 'T12:00').toLocaleDateString('pt-BR', { weekday: 'long', day: 'numeric', month: 'long' }) : ''}</p>
    </div>
    <div class="flex gap-2">
      <button class="btn" onclick={() => ir('/empresas?novo=1')}>Nova empresa</button>
      <button class="btn btn-primario" onclick={() => ir('/funil?novo=1')}>Nova oportunidade</button>
    </div>
  </div>

  <!-- F19-R01: os blocos das áreas; sem os dados ainda, só os ícones -->
  <div class="mb-5"><Blocos blocos={blocosDoCrm(d)} /></div>

  {#if !d}
    <Carregando />
  {:else}
    {@const p = d.hoje}
    {#if p.propostas_expiradas_agora > 0}
      <div class="mb-4 rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 t-texto text-alerta">
        {p.propostas_expiradas_agora} proposta(s) passaram da validade e foram marcadas como expiradas. <a class="link" href="#/propostas?status=expirada">Ver propostas</a>
      </div>
    {/if}

    <!-- os números do mês: nenhum repete uma linha da lista; cada um abre a lista dele -->
    <div class="mb-5 grid grid-cols-1 gap-3 sm:grid-cols-3" data-numeros>
      <Kpi rotulo="Funil aberto" valor={moedaCurta(p.totais.funil_aberto)} detalhe="{p.totais.oportunidades_abertas} oportunidades · ponderado {moedaCurta(p.totais.funil_ponderado)}" onclick={() => ir('/funil')} />
      <Kpi rotulo="Contatos em 30 dias" valor={inteiro(contatos)} detalhe="chegaram pelas Entradas" onclick={() => ir('/entradas')} />
      <Kpi rotulo="Clientes na carteira" valor={inteiro(d.carteira.resumo.clientes)} detalhe="{moedaCurta(d.carteira.resumo.recorrente_mensal)} por mês recorrente" onclick={() => ir('/carteira')} />
    </div>

    <div class="grid gap-4 lg:grid-cols-[1fr_380px]">
      <section class="card" data-precisa>
        <div class="card-titulo">Precisa de você <span class="font-normal text-texto-3">{lista.length}</span></div>
        <ul class="divide-y divide-borda">
          {#each lista as x (x.chave)}
            <li class="flex items-center gap-3 px-4 py-2.5">
              <span class="h-2 w-2 shrink-0 rounded-full {COR_GRAVIDADE[x.gravidade]}"></span>
              <div class="min-w-0 flex-1">
                <div class="truncate t-texto">{x.titulo}</div>
                {#if x.detalhe}<div class="truncate t-legenda text-texto-3">{x.detalhe}</div>{/if}
              </div>
              <a class="btn btn-sm" href={'#' + x.caminho}>{x.acao}</a>
            </li>
          {:else}
            <li class="px-4 py-8 text-center t-texto text-texto-3">Nada pendente. Bom momento para prospectar.</li>
          {/each}
        </ul>
      </section>

      <div class="space-y-4">
        <section class="card" data-agenda>
          <div class="card-titulo">Agenda de hoje <a class="link t-legenda font-normal" href="#/agenda">agenda completa</a></div>
          <div class="border-b border-borda px-4 py-2 t-legenda text-texto-2">{p.agenda.resumo.join(' ')}</div>
          <ListaTarefas tarefas={[...p.agenda.atrasadas, ...p.agenda.de_hoje]} onmudou={carregar} compacto vazio="Nada pendente para hoje." />
          {#if p.atividades.length}
            <div class="border-t border-borda px-4 pt-2 t-legenda font-semibold tracking-wider text-texto-3 uppercase">Atividades agendadas</div>
            <ul class="divide-y divide-borda">
              {#each p.atividades as a (a.id)}
                <li class="flex items-start gap-3 px-4 py-2.5">
                  <button class="mt-0.5 h-4 w-4 shrink-0 rounded border border-borda-forte hover:border-ok hover:bg-ok-suave" title="Concluir" aria-label="Concluir" onclick={() => concluir(a.id)}></button>
                  <div class="min-w-0 flex-1">
                    <div class="t-texto">{a.descricao}</div>
                    <div class="t-legenda text-texto-3">
                      {rotulo(TIPO_ATIVIDADE, a.tipo)} · <a class="link" href="#/empresas/{a.empresa_id}">{a.empresa_nome}</a>
                      {#if a.oportunidade_id} · <a class="link" href="#/oportunidades/{a.oportunidade_id}">{a.oportunidade_codigo}</a>{/if}
                      · {dataHora(a.data)}
                    </div>
                  </div>
                </li>
              {/each}
            </ul>
          {/if}
        </section>
        <PainelRadar />
      </div>
    </div>
  {/if}
</div>
