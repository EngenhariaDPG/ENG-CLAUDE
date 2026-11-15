<script lang="ts">
  import GanharOportunidade from '../GanharOportunidade.svelte';
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { ir } from '$lib/rota.svelte';
  import type { Atividade, Estagio, MotivoPerda, Oportunidade, Proposta, Tarefa } from '$lib/tipos';
  import { data, dataHora, ESTAGIOS, moeda, MOTIVOS_PERDA, ORIGENS_COMERCIAIS, relativo, rotulo, STATUS_PROPOSTA, TIPO_ATIVIDADE, tom } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Icone from '$lib/ui/Icone.svelte';
  import FormOportunidade from '../FormOportunidade.svelte';
  import FormAtividade from '../FormAtividade.svelte';
  import FormPerda from '../FormPerda.svelte';
  import ListaTarefas from '../../base/ListaTarefas.svelte';
  import FormTarefa from '../../base/FormTarefa.svelte';
  import QualificacaoOportunidade from '../QualificacaoOportunidade.svelte';

  let { id }: { id: number } = $props();
  let o = $state<Oportunidade | null>(null);
  let atividades = $state<Atividade[]>([]);
  let propostas = $state<Proposta[]>([]);
  let editar = $state(false);
  let atividade = $state(false);
  let perda = $state(false);
  let tarefas = $state<Tarefa[]>([]);
  let novaTarefa = $state(false);

  async function carregar() {
    try {
      o = await chamar('oportunidade_ver', { id });
      [atividades, propostas, tarefas] = await Promise.all([
        chamar('atividade_listar', { filtro: { oportunidade_id: id } }),
        chamar('proposta_listar', { filtro: { oportunidade_id: id } }),
        chamar('tarefa_listar', { filtro: { oportunidade_id: id, estado: 'pendente' } }),
      ]);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  // "Orçar no ERP" (2.38): só aparece com a integração com o Eng ERP ligada
  let comErp = $state(false);
  onMount(async () => {
    try {
      comErp = (await chamar('integracao_ver', {})).config.ativo;
    } catch {
      comErp = false;
    }
  });
  async function orcarNoErp() {
    await executar('integracao_orcar', { oportunidade_id: id }, 'Pedido enviado: o Eng ERP abre o orçamento na próxima conversa');
    carregar();
  }
  $effect(() => aoNovo(() => (atividade = true)));

  const aberta = $derived(o ? o.estagio !== 'ganha' && o.estagio !== 'perdida' : false);
  const etapas: Estagio[] = ['prospeccao', 'qualificacao', 'visita_tecnica', 'proposta', 'negociacao'];

  let ganhar = $state<number | null>(null);
  async function mover(e: Estagio) {
    if (await executar('oportunidade_mover', { id, estagio: e }, `Movida para ${ESTAGIOS[e]}`)) carregar();
  }
  async function perder(motivo: MotivoPerda) {
    if (await executar('oportunidade_perder', { id, motivo }, 'Marcada como perdida')) carregar();
  }
  async function reabrir() {
    if (await executar('oportunidade_reabrir', { id }, 'Oportunidade reaberta')) carregar();
  }
  async function novaProposta() {
    const r = await executar('proposta_criar', { oportunidade_id: id }, 'Proposta criada');
    if (r) ir(`/propostas/${r.proposta.id}`);
  }
</script>

<div class="w-full px-6 py-5">
  {#if !o}
    <Carregando />
  {:else}
    <a href="#/funil" class="mb-2 inline-flex items-center gap-1 text-xs text-texto-2 hover:text-texto"><Icone nome="seta" tamanho={12} />Funil</a>
    <div class="mb-4 flex flex-wrap items-start justify-between gap-3">
      <div>
        <div class="flex items-center gap-2"><h1 class="titulo-pagina">{o.titulo}</h1><Badge texto={rotulo(ESTAGIOS, o.estagio)} tom={tom(o.estagio)} /></div>
        <p class="sub">{o.codigo} · <a class="link" href="#/empresas/{o.empresa_id}">{o.empresa_nome}</a>{o.servico_nome ? ' · ' + o.servico_nome : ''} · criada em {data(o.criado_em)}</p>
      </div>
      <div class="flex flex-wrap gap-2">
        <button class="btn" onclick={() => (editar = true)}>Editar</button>
        <button class="btn" onclick={() => (atividade = true)}>Registrar atividade</button>
        {#if aberta}
          <button class="btn btn-perigo" onclick={() => (perda = true)}>Marcar como perdida</button>
          {#if comErp}<button class="btn" title="O Eng ERP abre um orçamento com este cliente e serviço" onclick={orcarNoErp}>Orçar no ERP</button>{/if}
          <button class="btn btn-primario" onclick={novaProposta}>Nova proposta</button>
        {:else}
          <button class="btn" onclick={reabrir}>Reabrir</button>
        {/if}
      </div>
    </div>

    {#if aberta}
      <div class="mb-4 flex overflow-hidden rounded-[4px] border border-borda">
        {#each etapas as e, i (e)}
          {@const atual = etapas.indexOf(o.estagio)}
          <button class="flex-1 border-r border-borda px-3 py-2 text-[12px] font-medium last:border-r-0 transition-colors
            {i < atual ? 'bg-acento-suave text-acento' : i === atual ? 'bg-acento text-white dark:text-[#0f141b]' : 'bg-superficie text-texto-2 hover:bg-superficie-2'}"
            onclick={() => mover(e)}>{ESTAGIOS[e]}</button>
        {/each}
        <button class="border-l border-borda bg-superficie px-4 text-[12px] font-medium text-ok hover:bg-ok-suave" onclick={() => (ganhar = id)}>Ganha ✓</button>
      </div>
    {:else if o.estagio === 'perdida'}
      <div class="mb-4 rounded-[2px] border border-perigo/30 bg-perigo-suave px-3 py-2 text-[13px] text-perigo">Perdida por: <b>{rotulo(MOTIVOS_PERDA, o.motivo_perda)}</b> em {data(o.fechada_em)}</div>
    {/if}

    <div class="grid gap-4 lg:grid-cols-[1fr_320px]">
      <div class="flex flex-col gap-4">
        <QualificacaoOportunidade oportunidadeId={id} onmudou={carregar} />
        <section class="card">
          <div class="card-titulo">Propostas <button class="btn btn-sm" disabled={!aberta} onclick={novaProposta}>Nova proposta</button></div>
          <table class="tabela">
            <tbody>
              {#each propostas as p (p.id)}
                <tr class="clicavel" onclick={() => ir(`/propostas/${p.id}`)}>
                  <td class="font-medium">{p.codigo} Rev.{p.revisao}</td>
                  <td><Badge texto={rotulo(STATUS_PROPOSTA, p.status)} tom={tom(p.status)} /></td>
                  <td>validade {data(p.validade)}</td>
                  <td class="num">{moeda(p.total)}</td>
                </tr>
              {:else}
                <tr><td class="py-6 text-center text-texto-3">Nenhuma proposta ainda.</td></tr>
              {/each}
            </tbody>
          </table>
        </section>
        <section class="card">
          <div class="card-titulo">Tarefas pendentes <button class="btn btn-sm" onclick={() => (novaTarefa = true)}>Nova tarefa</button></div>
          <ListaTarefas {tarefas} onmudou={carregar} compacto vazio="Nenhuma tarefa pendente." />
        </section>
        <section class="card">
          <div class="card-titulo">Atividades</div>
          <ul class="divide-y divide-borda">
            {#each atividades as a (a.id)}
              <li class="px-4 py-2.5">
                <div class="text-[11px] text-texto-3"><b class="text-texto-2">{rotulo(TIPO_ATIVIDADE, a.tipo)}</b> · {dataHora(a.data)} {#if !a.concluida}<Badge texto="agendada" tom="amarelo" />{/if}</div>
                <p class="text-[13px] whitespace-pre-line">{a.descricao}</p>
              </li>
            {:else}
              <li class="py-6 text-center text-[13px] text-texto-3">Nenhuma atividade registrada.</li>
            {/each}
          </ul>
        </section>
      </div>
      <aside class="card self-start p-4 text-[13px]">
        <div class="mb-3"><span class="rotulo">Valor estimado</span><span class="text-xl font-semibold tabular-nums">{moeda(o.valor_estimado)}</span></div>
        <div class="mb-3"><span class="rotulo">Probabilidade</span>{Number(o.probabilidade)}% · ponderado {moeda(Number(o.valor_estimado) * Number(o.probabilidade) / 100)}</div>
        <div class="mb-3">
          <span class="rotulo">Origem</span>
          {#if o.origem_comercial}{rotulo(ORIGENS_COMERCIAIS, o.origem_comercial)}{o.origem_detalhe ? ' — ' + o.origem_detalhe : ''}
          {:else}<span class="text-alerta">Não informada</span> <button class="link text-[12px]" onclick={() => (editar = true)}>informar</button>{/if}
          {#if o.parceiro_nome}<div class="text-[12px]">indicado por <a class="link" href="#/parceiros">{o.parceiro_nome}</a></div>{/if}
          {#if o.campanha_id}<div><a class="link text-[12px]" href="#/campanhas/{o.campanha_id}">ver campanha</a></div>{/if}
          {#if o.hipotese_id}<div><a class="link text-[12px]" href="#/vendas/hipoteses/{o.hipotese_id}">ver hipótese</a></div>{/if}
        </div>
        <div class="mb-3">
          <span class="rotulo">Próximo follow-up</span>
          {#if o.proxima_atividade_em}{data(o.proxima_atividade_em)} <span class="text-texto-3">({relativo(o.proxima_atividade_em)})</span>
          {:else if aberta}<span class="text-perigo">Não definido</span>{:else}—{/if}
        </div>
      </aside>
    </div>

    <FormOportunidade bind:aberto={editar} oportunidade={o} onsalvo={carregar} />
    <FormAtividade bind:aberto={atividade} empresaId={o.empresa_id} oportunidadeId={o.id} onsalvo={carregar} />
    <FormPerda bind:aberto={perda} onconfirmar={perder} />
    <FormTarefa bind:aberto={novaTarefa} oportunidadeId={o.id} onsalvo={carregar} />
  {/if}
</div>

<GanharOportunidade bind:oportunidadeId={ganhar} onmudou={carregar} />
