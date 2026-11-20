<script lang="ts">
  // A ficha da oportunidade. Desde a 2.43 (F4-R04, docs/acabamento/fase-4.md) no molde de ficha da
  // fase 3: o cabeçalho com o caminho (Empresas › empresa › oportunidade), a situação, uma ação principal
  // (Nova proposta; Reabrir quando fechada) e o menu "…"; a barra de etapas com os estágios do funil
  // (clique numa etapa para mover); as abas Resumo, Qualificação e visita, Propostas e Atividades.
  import GanharOportunidade from '../GanharOportunidade.svelte';
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { ir } from '$lib/rota.svelte';
  import type { Atividade, Estagio, MotivoPerda, Oportunidade, Proposta, Tarefa } from '$lib/tipos';
  import { data, dataHora, ESTAGIOS, moeda, MOTIVOS_PERDA, ORIGENS_COMERCIAIS, relativo, rotulo, STATUS_PROPOSTA, TIPO_ATIVIDADE, tom } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import BarraEtapas from '$lib/ui/ficha/BarraEtapas.svelte';
  import CabecalhoFicha from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import { lembrarOportunidade } from '../../painel/inicio';
  import type { OrcamentoDoErp } from '$lib/gerado/api';
  import { erpLigado } from '../erp';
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
      lembrarOportunidade(id); // para a tela inicial "a última oportunidade aberta" (F4-R03)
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
  // "Orçar no ERP" (2.38): só aparece com a integração com o Eng ERP ligada. Desde a 2.44 (F5-R04,
  // docs/acabamento/fase-5.md) o ERP é o dono do preço: com ele ligado, "Orçar no Eng ERP" é a ação
  // principal (a proposta com preço daqui sai de cena) e o Resumo mostra o último orçamento de lá.
  let comErp = $state(false);
  let orcErp = $state<OrcamentoDoErp | null>(null);
  onMount(async () => {
    comErp = await erpLigado();
    if (comErp) orcErp = await chamar('erp_orcamento', { oportunidade_id: id }).catch(() => null);
  });
  async function orcarNoErp() {
    await executar('integracao_orcar', { oportunidade_id: id }, 'Pedido enviado: o Eng ERP abre o orçamento na próxima conversa');
    carregar();
  }
  $effect(() => aoNovo(() => (atividade = true)));

  const aberta = $derived(o ? o.estagio !== 'ganha' && o.estagio !== 'perdida' : false);
  const etapas: Estagio[] = ['prospeccao', 'qualificacao', 'visita_tecnica', 'proposta', 'negociacao'];
  /** A barra: os estágios abertos e a "Ganha" no fim; a perdida fica fora do caminho, em vermelho. */
  const barra = [...etapas, 'ganha' as Estagio].map((e) => ({ id: e, rotulo: ESTAGIOS[e] }));
  let aba = $state('resumo');
  const abas = $derived([
    { id: 'resumo', rotulo: 'Resumo' },
    { id: 'qualificacao', rotulo: 'Qualificação e visita' },
    { id: 'propostas', rotulo: 'Propostas', contagem: propostas.length },
    { id: 'atividades', rotulo: 'Atividades', contagem: atividades.length },
  ]);
  /** A etapa clicada na barra: a "Ganha" pede o aceite; as outras movem direto. */
  function escolherEtapa(e: string) {
    if (e === 'ganha') ganhar = id;
    else mover(e as Estagio);
  }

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
    <CabecalhoFicha
      caminho={[{ rotulo: 'Empresas', href: '#/empresas' }, { rotulo: o.empresa_nome ?? 'Empresa', href: `#/empresas/${o.empresa_id}` }, { rotulo: o.codigo }]}
      codigo={o.codigo} titulo={o.titulo} situacao={{ texto: rotulo(ESTAGIOS, o.estagio), tom: tom(o.estagio) }}
      principal={!aberta ? { rotulo: 'Reabrir', acao: reabrir } : comErp ? { rotulo: 'Orçar no Eng ERP', acao: orcarNoErp } : { rotulo: 'Nova proposta', acao: novaProposta }}
      acoes={[
        { rotulo: 'Editar a oportunidade', acao: () => (editar = true) },
        ...(aberta ? [{ rotulo: 'Marcar como ganha', acao: () => (ganhar = id) }, { rotulo: 'Marcar como perdida', perigo: true, acao: () => (perda = true) }] : []),
      ]}>
      {#snippet detalhe()}
        {#if o?.servico_nome}<span>{o.servico_nome}</span>{/if}
        <span class="font-medium tabular-nums">{moeda(o?.valor_estimado)}</span>
        <span>criada em {data(o?.criado_em)}</span>
      {/snippet}
      {#snippet botoes()}<button class="btn" onclick={() => (atividade = true)}>Registrar atividade</button>{/snippet}
      {#snippet abaixo()}
        <BarraEtapas etapas={barra} atual={o?.estagio ?? ''} fora={o?.estagio === 'perdida' ? { rotulo: 'Perdida', tom: 'vermelho' } : undefined}
          onescolher={aberta ? escolherEtapa : undefined} />
      {/snippet}
    </CabecalhoFicha>

    {#if o.estagio === 'perdida'}
      <div class="mb-4 rounded-[2px] border border-perigo/30 bg-perigo-suave px-3 py-2 text-[13px] text-perigo">Perdida por: <b>{rotulo(MOTIVOS_PERDA, o.motivo_perda)}</b> em {data(o.fechada_em)}</div>
    {/if}

    <Abas {abas} bind:atual={aba} />
    <div class="mt-4">
      {#if aba === 'resumo'}
        <div class="grid gap-4 lg:grid-cols-[1fr_320px]">
          <div class="flex flex-col gap-4">
            <section class="card">
              <div class="card-titulo">Tarefas pendentes <button class="btn btn-sm" onclick={() => (novaTarefa = true)}>Nova tarefa</button></div>
              <ListaTarefas {tarefas} onmudou={carregar} compacto vazio="Nenhuma tarefa pendente." />
            </section>
            <section class="card">
              <div class="card-titulo">Últimas atividades <button class="btn btn-sm font-normal" onclick={() => (aba = 'atividades')}>Ver todas</button></div>
              <ul class="divide-y divide-borda">
                {#each atividades.slice(0, 3) as a (a.id)}
                  <li class="px-4 py-2"><div class="text-[11px] text-texto-3"><b class="text-texto-2">{rotulo(TIPO_ATIVIDADE, a.tipo)}</b> · {dataHora(a.data)}</div><p class="truncate text-[13px]">{a.descricao}</p></li>
                {:else}
                  <li class="py-4 text-center text-[13px] text-texto-3">Nenhuma atividade registrada.</li>
                {/each}
              </ul>
            </section>
          </div>
          <aside class="card self-start p-4 text-[13px]" data-resumo>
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
            {#if comErp}
              <div class="mb-3" data-orcamento-erp>
                <span class="rotulo">Orçamento no Eng ERP</span>
                {#if orcErp}{orcErp.numero} · {orcErp.status} · <span class="tabular-nums">{orcErp.valor ? moeda(orcErp.valor) : '—'}</span>
                {:else}<span class="text-texto-3">ainda não orçado</span>{/if}
              </div>
            {/if}
            <div class="mb-3">
              <span class="rotulo">Próximo passo</span>
              {#if o.proxima_atividade_em}{o.proximo_passo ?? 'contato'} · {data(o.proxima_atividade_em)} <span class="text-texto-3">({relativo(o.proxima_atividade_em)})</span>
              {:else if aberta}<span class="text-perigo">Não definido</span>{:else}—{/if}
            </div>
          </aside>
        </div>
      {:else if aba === 'qualificacao'}
        <QualificacaoOportunidade oportunidadeId={id} onmudou={carregar} fechada={!aberta} />
      {:else if aba === 'propostas'}
        <section class="card">
          <div class="card-titulo">Propostas
            {#if comErp}<span class="font-normal text-texto-3">o preço sai do Eng ERP: use "Orçar no Eng ERP"</span>
            {:else}<button class="btn btn-sm" disabled={!aberta} onclick={novaProposta}>Nova proposta</button>{/if}
          </div>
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
      {:else}
        <section class="card">
          <div class="card-titulo">Atividades <button class="btn btn-sm" onclick={() => (atividade = true)}>Registrar atividade</button></div>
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
      {/if}
    </div>

    <FormOportunidade bind:aberto={editar} oportunidade={o} onsalvo={carregar} />
    <FormAtividade bind:aberto={atividade} empresaId={o.empresa_id} oportunidadeId={o.id} onsalvo={carregar} />
    <FormPerda bind:aberto={perda} onconfirmar={perder} />
    <FormTarefa bind:aberto={novaTarefa} oportunidadeId={o.id} onsalvo={carregar} />
  {/if}
</div>

<GanharOportunidade bind:oportunidadeId={ganhar} onmudou={carregar} />
