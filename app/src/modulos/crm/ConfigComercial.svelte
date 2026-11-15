<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import type { ConfigAgenda, ConfigVendas, HistoricoUso, Preferencias } from '$lib/tipos';
  import { data } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Questionario from '../base/Questionario.svelte';

  let ag = $state<ConfigAgenda | null>(null);
  let vd = $state<ConfigVendas | null>(null);
  let uso = $state<HistoricoUso | null>(null);
  let fu = $state('');
  let cob = $state('');
  let ren = $state('');
  let questionario = $state(false);

  const lista = (s: string) => s.split(/[,; ]+/).map(Number).filter((n) => Number.isFinite(n) && n > 0);

  async function carregar() {
    try {
      const p = await chamar('sistema_preferencias');
      ag = p.agenda;
      vd = p.vendas;
      fu = ag.followup_dias.join(', ');
      cob = ag.cobranca_dias.join(', ');
      ren = ag.renovacao_dias.join(', ');
      uso = await chamar('uso_historico');
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  async function salvar() {
    if (!ag || !vd) return;
    const r = await executar('sistema_preferencias_salvar', {
      agenda: {
        ...ag,
        limite_diario: Number(ag.limite_diario),
        followup_dias: lista(fu),
        cobranca_dias: lista(cob),
        renovacao_dias: lista(ren),
        indicacao_dias: Number(ag.indicacao_dias),
        relacionado_dias: Number(ag.relacionado_dias),
        followup_lead_dias: Number(ag.followup_lead_dias),
      },
      vendas: {
        ...vd,
        taxa_por_forca: vd.taxa_por_forca.map(Number) as ConfigVendas['taxa_por_forca'],
        amostra_piloto: Number(vd.amostra_piloto),
        meta_resposta_pct: Number(vd.meta_resposta_pct),
        meta_propostas: Number(vd.meta_propostas),
        prazo_piloto_dias: Number(vd.prazo_piloto_dias),
        abandonar_abaixo_pct: Number(vd.abandonar_abaixo_pct),
        margem_minima_pct: Number(vd.margem_minima_pct),
      },
    }, 'Agenda e vendas salvas');
    if (r) carregar();
  }
</script>

<section class="card mb-4" id="agenda">
  <div class="card-titulo">Agenda e vendas <span class="font-normal text-texto-3">quando o Eng marca tarefas e como calcula o mercado</span></div>
  {#if !ag || !vd}
    <Carregando />
  {:else}
    <form class="space-y-4 p-4" onsubmit={(e) => { e.preventDefault(); salvar(); }}>
      <div class="grade-form">
        <Campo rotulo="Tarefas automáticas por dia" dica="Passou disso, vão para o próximo dia útil (urgentes não contam)"><input class="input w-24" type="number" min="1" max="100" bind:value={ag.limite_diario} /></Campo>
        <Campo rotulo="Follow-up de proposta (dias após enviar)"><input class="input" bind:value={fu} placeholder="3, 7, 15" /></Campo>
        <p class="text-[12px] text-texto-3">Os toques para o lead que não respondeu (WhatsApp, ligação, e-mail) ficam na cadência de cada campanha.</p>
        <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={ag.questionario_semanal} /> Lembrar do questionário de uso toda sexta-feira</label>
      </div>
      <div>
        <div class="rotulo">Taxa esperada de fechamento pela força do motivo</div>
        <div class="flex flex-wrap gap-3">
          {#each [4, 3, 2, 1, 0] as i (i)}
            <label class="flex items-center gap-1.5 text-[13px]">força {i + 1}: <input class="input w-20" type="number" step="0.1" min="0" max="100" bind:value={vd.taxa_por_forca[i]} />%</label>
          {/each}
        </div>
        <p class="mt-1 text-[11px] text-texto-3">Depois de um piloto, a hipótese passa a usar a taxa real medida.</p>
      </div>
      <div class="grade-form">
        <Campo rotulo="Amostra padrão do piloto"><input class="input w-24" type="number" min="5" max="500" bind:value={vd.amostra_piloto} /></Campo>
        <Campo rotulo="Prazo do piloto (dias)"><input class="input w-24" type="number" min="1" bind:value={vd.prazo_piloto_dias} /></Campo>
        <Campo rotulo="Meta de resposta do piloto (%)"><input class="input w-24" type="number" min="1" max="100" bind:value={vd.meta_resposta_pct} /></Campo>
        <Campo rotulo="Meta de propostas do piloto"><input class="input w-24" type="number" min="0" bind:value={vd.meta_propostas} /></Campo>
        <Campo rotulo="Sugerir abandonar abaixo de (% de resposta)"><input class="input w-24" type="number" step="0.5" min="0" bind:value={vd.abandonar_abaixo_pct} /></Campo>
        <Campo rotulo="Margem mínima das propostas (% do preço)" dica="a composição do preço avisa quando a proposta fica abaixo"><input class="input w-24" type="number" step="1" min="0" max="90" bind:value={vd.margem_minima_pct} /></Campo>
      </div>
      <div class="flex justify-end"><button class="btn btn-primario">Salvar</button></div>
    </form>
    <div class="flex flex-wrap items-center gap-3 border-t border-borda px-4 py-3 text-[13px]">
      <span class="font-medium">Horas fora da engenharia</span>
      {#if uso && uso.respostas.length}
        <span class="text-texto-2">início: <b>{uso.inicio_media}</b> h/semana{uso.atual_media ? ` · agora: ` : ''}{#if uso.atual_media}<b>{uso.atual_media}</b> h/semana{/if} · {uso.respostas.length} resposta(s), última em {data(uso.respostas[uso.respostas.length - 1].data)}</span>
      {:else}<span class="text-texto-3">Nenhuma resposta ainda.</span>{/if}
      <button class="btn btn-sm ml-auto" onclick={() => (questionario = true)}>{uso?.respondeu_esta_semana ? 'Responder de novo' : 'Responder esta semana'}</button>
    </div>
  {/if}
</section>

<Questionario bind:aberto={questionario} onsalvo={carregar} />
