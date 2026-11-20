<script lang="ts">
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { data, dataHora, inteiro, moeda, pct, relativo, rotulo, SITUACOES_HIPOTESE, SUGESTOES_PILOTO, TIPOS_EVIDENCIA, TIPOS_MOTIVO, tom } from '$lib/formato';
  import type { Hipotese, SituacaoHipotese, TipoEvidencia } from '$lib/tipos';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import FormHipotese from '../FormHipotese.svelte';

  let { id }: { id: number } = $props();
  let h = $state<Hipotese | null>(null);
  let editar = $state(false);
  let evid = $state(false);
  let ev = $state({ tipo: 'conversa_dor' as TipoEvidencia, descricao: '', link: '', pontos: 15 });
  let situacao = $state(false);
  let nova = $state<SituacaoHipotese | ''>('');
  let decisao = $state('');
  let arquivar = $state(false);
  let medindo = $state(false);

  async function carregar() {
    try {
      h = await chamar('hipotese_ver', { id });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  async function medir() {
    medindo = true;
    const r = await executar('hipotese_medir', { id }, 'Tamanho medido na base da Receita');
    if (r) h = r;
    medindo = false;
  }
  async function salvarEvidencia() {
    const r = await executar('evidencia_adicionar', {
      hipotese_id: id,
      dados: { tipo: ev.tipo, descricao: ev.descricao, link: ev.link || null, pontos: ev.tipo === 'contra' ? -Math.abs(ev.pontos) : null },
    }, 'Evidência registrada');
    if (r) {
      h = r;
      evid = false;
    }
  }
  const formSalvarEvidencia = new Formulario(salvarEvidencia);
  async function removerEvidencia(eid: number) {
    const r = await executar('evidencia_remover', { id: eid }, 'Evidência removida');
    if (r) h = r;
  }
  async function salvarSituacao() {
    if (!nova) return;
    const r = await executar('hipotese_situacao', { id, situacao: nova, decisao: decisao || null }, 'Situação atualizada');
    if (r) {
      h = r;
      situacao = false;
    }
  }
  const formSalvarSituacao = new Formulario(salvarSituacao);
  async function aceitar() {
    if (await executar('hipotese_aceitar', { id }, 'Hipótese aceita')) carregar();
  }
  async function confirmarArquivo() {
    if (await executar('hipotese_arquivar', { id }, 'Hipótese arquivada')) ir('/vendas?aba=mercado');
  }
</script>

<div class="w-full px-6 py-5">
  {#if !h}
    <Carregando />
  {:else}
    {@const c = h.calculo}
    <a class="link text-[12px]" href="#/vendas?aba=mercado">← Mercado</a>
    <div class="mb-4 flex flex-wrap items-start justify-between gap-3">
      <div>
        <div class="flex flex-wrap items-center gap-2">
          <h1 class="titulo-pagina">{h.nome}</h1>
          <Badge texto={rotulo(SITUACOES_HIPOTESE, h.situacao)} tom={tom(h.situacao)} />
          {#if h.origem === 'ia'}<Badge texto="sugerida pela IA" tom="cinza" />{/if}
        </div>
        <p class="sub">{h.codigo} · {h.servico_nome} · segmento {h.segmento_nome} · criada em {data(h.criado_em)}</p>
      </div>
      <div class="flex flex-wrap gap-2">
        {#if h.origem === 'ia'}<button class="btn btn-primario" onclick={aceitar}>Aceitar sugestão</button>{/if}
        <button class="btn" onclick={() => (editar = true)}>Editar</button>
        <button class="btn" onclick={() => { nova = h?.situacao ?? 'ideia'; decisao = ''; situacao = true; }}>Mudar situação</button>
        <button class="btn btn-fantasma" onclick={() => (arquivar = true)}>Arquivar</button>
        {#if h.situacao !== 'abandonada'}
          <button class="btn btn-primario" onclick={() => ir(`/campanhas/nova?hipotese=${id}&piloto=1`)}>Rodar piloto</button>
          {#if h.situacao === 'validada'}<button class="btn" onclick={() => ir(`/campanhas/nova?hipotese=${id}`)}>Campanha completa</button>{/if}
        {/if}
      </div>
    </div>

    <div class="mb-4 grid grid-cols-2 gap-px overflow-hidden rounded-[4px] border border-borda bg-borda sm:grid-cols-6">
      {#each [
        ['Empresas', c.tamanho === null ? '—' : inteiro(c.tamanho)],
        ['Força', c.forca_max ? String(c.forca_max) : '—'],
        [c.taxa_e_real ? 'Taxa real' : 'Taxa esperada', pct(c.taxa_usada_pct, 2)],
        ['Ticket', moeda(c.ticket)],
        ['Potencial', moeda(c.potencial)],
        ['Confiança', `${c.confianca}/100`],
      ] as [r, v] (r)}
        <div class="bg-superficie px-3 py-2"><div class="text-[11px] text-texto-3">{r}</div><div class="text-[15px] font-semibold tabular-nums">{v}</div></div>
      {/each}
    </div>
    <div class="mb-4 flex flex-wrap items-center gap-3 rounded-[2px] border border-borda bg-superficie px-4 py-3 text-[13px]">
      <span>Prioridade <b class="text-lg tabular-nums">{moeda(c.prioridade)}</b></span>
      <span class="text-texto-2">= potencial × confiança</span>
      <button class="btn btn-sm ml-auto" disabled={medindo} onclick={medir}>{medindo ? 'Medindo…' : h.tamanho_em ? 'Medir de novo' : 'Medir o segmento'}</button>
      {#if h.tamanho_em}<span class="text-[11px] text-texto-3">medido {relativo(h.tamanho_em)}</span>{/if}
    </div>
    <ul class="mb-4 list-disc space-y-0.5 pl-5 text-[12px] text-texto-2">{#each c.explicacao as e, i (i)}<li>{e}</li>{/each}</ul>

    <div class="grid gap-4 lg:grid-cols-2">
      <section class="card">
        <div class="card-titulo">Motivos de compra <button class="link text-xs font-normal" onclick={() => (editar = true)}>alterar</button></div>
        <ul class="divide-y divide-borda">
          {#each h.motivos as m (m.id)}
            <li class="flex gap-3 px-4 py-2 text-[13px]"><b class="w-4 tabular-nums">{m.forca}</b><div><div>{m.descricao}</div><div class="text-[11px] text-texto-3">{TIPOS_MOTIVO[m.tipo]}{m.referencia ? ' · ' + m.referencia : ''}</div></div></li>
          {:else}
            <li class="px-4 py-6 text-center text-[13px] text-texto-3">Sem motivo: a taxa esperada fica zero. Ligue ao menos um.</li>
          {/each}
        </ul>
      </section>

      <section class="card">
        <div class="card-titulo">Evidências <button class="btn btn-sm" onclick={() => { ev = { tipo: 'conversa_dor', descricao: '', link: '', pontos: 15 }; evid = true; }}>Adicionar</button></div>
        <ul class="divide-y divide-borda">
          {#each h.evidencias as e (e.id)}
            <li class="group flex items-start gap-3 px-4 py-2 text-[13px]">
              <b class="w-8 shrink-0 tabular-nums {e.pontos < 0 ? 'text-perigo' : 'text-ok'}">{e.pontos > 0 ? '+' : ''}{e.pontos}</b>
              <div class="min-w-0 flex-1">
                <div>{e.descricao}</div>
                <div class="text-[11px] text-texto-3">{TIPOS_EVIDENCIA[e.tipo]?.replace(/ \(.*\)$/, '')} · {dataHora(e.criado_em)}{e.origem !== 'engenheiro' ? ` · ${e.origem}` : ''}
                  {#if e.link} · <a class="link" href={e.link} target="_blank" rel="noopener">link</a>{/if}</div>
              </div>
              <button class="btn btn-fantasma btn-sm opacity-0 group-hover:opacity-100" aria-label="Remover" onclick={() => removerEvidencia(e.id)}>✕</button>
            </li>
          {:else}
            <li class="px-4 py-6 text-center text-[13px] text-texto-3">Sem evidências: confiança começa em 20. Já vendeu isso? Recebeu pedido? Viu fiscalização? Registre.</li>
          {/each}
        </ul>
      </section>
    </div>

    <section class="card mt-4">
      <div class="card-titulo">Pilotos</div>
      {#if !h.pilotos.length}
        <p class="px-4 py-6 text-center text-[13px] text-texto-3">Nenhum piloto ainda. Um piloto sorteia ~25 empresas do segmento, você aborda em 3 semanas e decide com números.</p>
      {:else}
        <table class="tabela">
          <thead><tr><th>Piloto</th><th class="num">Abordadas</th><th class="num">Resposta</th><th class="num">Propostas</th><th class="num">Fechadas</th><th>Prazo</th><th>Situação</th></tr></thead>
          <tbody>
            {#each h.pilotos as p (p.campanha_id)}
              <tr class="clicavel" onclick={() => ir(`/campanhas/${p.campanha_id}`)}>
                <td><div class="font-medium">{p.codigo}</div><div class="text-[11px] text-texto-3">{p.nome}</div></td>
                <td class="num">{p.placar.abordadas}/{Math.min(p.amostra, p.placar.leads)}</td>
                <td class="num">{pct(p.placar.taxa_resposta_pct)}</td>
                <td class="num">{p.placar.propostas}</td>
                <td class="num">{p.placar.fechadas}</td>
                <td>{data(p.prazo)}</td>
                <td><Badge texto={rotulo(SUGESTOES_PILOTO, p.sugestao)} tom={tom(p.sugestao)} /></td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </section>

    {#if h.notas || h.decisao}
      <section class="card mt-4 p-4 text-[13px]">
        {#if h.notas}<div class="mb-2"><span class="rotulo">Notas</span><p class="whitespace-pre-line">{h.notas}</p></div>{/if}
        {#if h.decisao}<div><span class="rotulo">Última decisão</span><p class="whitespace-pre-line">{h.decisao}</p></div>{/if}
      </section>
    {/if}

    <FormHipotese bind:aberto={editar} hipotese={h} onsalvo={(x) => (h = x)} />
  {/if}
</div>

<FormModal bind:aberto={evid} titulo="Nova evidência" form={formSalvarEvidencia} classe="">
  <div class="space-y-3">
    <Campo rotulo="Tipo">
      <select class="input" bind:value={ev.tipo}>{#each Object.entries(TIPOS_EVIDENCIA) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
    </Campo>
    {#if ev.tipo === 'contra'}
      <Campo rotulo="Peso (10 a 25)"><input class="input w-24" type="number" min="10" max="25" bind:value={ev.pontos} /></Campo>
    {/if}
    <Campo rotulo="O que aconteceu" obrigatorio><textarea class="input" rows="2" bind:value={ev.descricao} placeholder="Ex.: Padaria Pão Bom pediu orçamento depois da visita da vigilância"></textarea></Campo>
    <Campo rotulo="Link (opcional)"><input class="input" bind:value={ev.link} placeholder="https://" /></Campo>
  </div>
</FormModal>

<FormModal bind:aberto={situacao} titulo="Situação da hipótese" largura="max-w-md" form={formSalvarSituacao} classe="">
  <div class="space-y-3">
    <Campo rotulo="Situação">
      <select class="input" bind:value={nova}>{#each Object.entries(SITUACOES_HIPOTESE) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
    </Campo>
    <Campo rotulo="Por quê (fica registrado)"><textarea class="input" rows="2" bind:value={decisao}></textarea></Campo>
  </div>
</FormModal>

<Confirmar bind:aberto={arquivar} titulo="Arquivar hipótese?" texto="Sai do mercado. Pilotos e campanhas continuam." rotulo="Arquivar" perigo onconfirmar={confirmarArquivo} />
