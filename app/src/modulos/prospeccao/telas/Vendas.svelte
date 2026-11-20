<script lang="ts">
  import NumerosPorCanal from '../NumerosPorCanal.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { untrack } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { ir, rota } from '$lib/rota.svelte';
  import { aoNovo } from '$lib/atalhos';
  import {
    data, decimalParaInput, inteiro, mesAtual, mesExtenso, moeda, moedaCurta, MOTIVOS_PERDA, ORIGENS_COMERCIAIS, paraDecimal, pct, relativo, rotulo,
    SITUACOES_HIPOTESE, SUGESTOES_PILOTO, TIPOS_MOTIVO, tom, cnae as fmtCnae,
  } from '$lib/formato';
  import type { ItemMercado, Motivo, Revisao, Segmento } from '$lib/tipos';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import FormHipotese from '../FormHipotese.svelte';
  import FormMotivo from '../FormMotivo.svelte';
  import BarraProgresso from '$lib/ui/BarraProgresso.svelte';
  import Icone from '$lib/ui/Icone.svelte';
  import type { Progresso, Servico } from '$lib/tipos';

  let aba = $state(rota.consulta.get('aba') ?? 'revisao');
  let r = $state<Revisao | null>(null);
  let mercado = $state<ItemMercado[] | null>(null);
  let abandonadas = $state(false);
  let motivos = $state<Motivo[] | null>(null);
  let segmentos = $state<Segmento[] | null>(null);
  let tamanhos = $state<Record<number, number | string>>({});

  let novaHipotese = $state(false);
  let motivoEditando = $state<Motivo | null>(null);
  let formMotivo = $state(false);
  let arquivarMotivo = $state<Motivo | null>(null);
  let confirmarArquivoMotivo = $state(false);
  let arquivarSegmento = $state<Segmento | null>(null);
  let confirmarArquivoSegmento = $state(false);

  let metaAberta = $state(false);
  let metaMes = $state(mesAtual());
  let metaValor = $state('');

  async function carregar() {
    try {
      if (aba === 'revisao') r = await chamar('revisao_comercial');
      else if (aba === 'mercado') mercado = await chamar('mercado', { incluir_abandonadas: abandonadas });
      else if (aba === 'motivos') motivos = await chamar('motivo_listar');
      else if (aba === 'segmentos') segmentos = await chamar('segmento_listar');
    } catch (e) {
      tratarErro(e);
    }
  }
  // a aba fica na URL (links de outras telas abrem a aba certa)
  $effect(() => {
    const q = rota.consulta.get('aba') ?? 'revisao';
    untrack(() => {
      if (q !== aba) aba = q;
    });
  });
  $effect(() => {
    const a = aba;
    untrack(() => {
      if ((rota.consulta.get('aba') ?? 'revisao') !== a) ir(`/vendas?aba=${a}`);
      carregar();
    });
  });
  $effect(() =>
    aoNovo(() => {
      if (aba === 'mercado') novaHipotese = true;
      else if (aba === 'motivos') { motivoEditando = null; formMotivo = true; }
      else if (aba === 'segmentos') ir('/campanhas/nova?modo=segmento');
    }),
  );

  function abrirMeta() {
    metaMes = r?.meta.mes ?? mesAtual();
    metaValor = r?.meta.meta ? decimalParaInput(r.meta.meta) : '';
    metaAberta = true;
  }
  async function salvarMeta() {
    const valor = paraDecimal(metaValor);
    if (valor == null) return tratarErro(new Error('Informe o valor da meta'));
    if (await executar('meta_definir', { mes: metaMes, valor }, 'Meta definida')) {
      metaAberta = false;
      carregar();
    }
  }
  const formSalvarMeta = new Formulario(salvarMeta);

  async function medirSegmento(s: Segmento) {
    tamanhos[s.id] = '…';
    try {
      const c = await chamar('segmento_tamanho', { filtros: s.filtros });
      tamanhos[s.id] = c.ufs_faltando.length ? `importe ${c.ufs_faltando.join(', ')}` : c.total;
    } catch (e) {
      tamanhos[s.id] = '—';
      tratarErro(e);
    }
  }
  async function confirmarMotivo() {
    if (arquivarMotivo && (await executar('motivo_arquivar', { id: arquivarMotivo.id }, 'Motivo arquivado'))) carregar();
  }
  async function confirmarSegmento() {
    if (arquivarSegmento && (await executar('segmento_arquivar', { id: arquivarSegmento.id }, 'Segmento arquivado'))) carregar();
  }

  // ---- mapa de mercado com a IA
  let sug = $state<Progresso | null>(null);
  let sugerirAberto = $state(false);
  let servicosSug = $state<Servico[]>([]);
  let escolhidos = $state<number[]>([]);
  let tSug: ReturnType<typeof setTimeout> | undefined;
  async function acompanhar() {
    clearTimeout(tSug);
    try {
      const antes = sug?.ativo;
      sug = await chamar('mercado_sugerir_status');
      if (sug.ativo) tSug = setTimeout(acompanhar, 1500);
      else if (antes && aba === 'mercado') carregar();
    } catch {
      /* sem banco */
    }
  }
  $effect(() => {
    acompanhar();
    return () => clearTimeout(tSug);
  });
  async function abrirSugestao() {
    servicosSug = await chamar('servico_listar').catch(() => []);
    escolhidos = servicosSug.map((x) => x.id);
    sugerirAberto = true;
  }
  async function sugerir() {
    const r = await executar('mercado_sugerir', { servicos: escolhidos });
    if (r) {
      sugerirAberto = false;
      sug = r;
      acompanhar();
    }
  }

  const barra = (v: number, meta: number) => (meta > 0 ? Math.min(100, Math.round((v / meta) * 100)) : 0);
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4 flex flex-wrap items-end justify-between gap-3">
    <div>
      <h1 class="titulo-pagina">Vendas</h1>
      <p class="sub">Defina o mercado, teste com pilotos pequenos, escale o que funciona. Tudo funciona à mão; a IA só sugere.</p>
    </div>
    <div class="flex gap-2">
      {#if aba === 'mercado'}
        <button class="btn" disabled={!!sug?.ativo} onclick={abrirSugestao}><Icone nome="ia" tamanho={13} />Sugerir com a IA</button>
        <button class="btn btn-primario" onclick={() => (novaHipotese = true)}>Nova hipótese</button>
      {/if}
      {#if aba === 'motivos'}<button class="btn btn-primario" onclick={() => { motivoEditando = null; formMotivo = true; }}>Novo motivo</button>{/if}
      {#if aba === 'segmentos'}<button class="btn btn-primario" onclick={() => ir('/campanhas/nova?modo=segmento')}>Novo segmento</button>{/if}
      {#if aba === 'revisao'}<button class="btn" onclick={abrirMeta}>Definir meta</button>{/if}
    </div>
  </div>

  <div class="mb-4">
    <Abas abas={[{ id: 'revisao', rotulo: 'Revisão da semana' }, { id: 'mercado', rotulo: 'Mercado' }, { id: 'motivos', rotulo: 'Motivos de compra' }, { id: 'segmentos', rotulo: 'Segmentos' }]} bind:atual={aba} />
  </div>

  {#if aba === 'revisao'}
    {#if !r}
      <Carregando />
    {:else}
      {#if r.acoes.length}
        <section class="mb-4 rounded-[2px] border border-acento/30 bg-acento-suave px-4 py-3 text-[13px]">
          <div class="mb-1 font-medium text-acento">O que fazer esta semana</div>
          <ul class="list-disc space-y-0.5 pl-5">{#each r.acoes as a, i (i)}<li>{a}</li>{/each}</ul>
        </section>
      {/if}

      <div class="grid gap-4 lg:grid-cols-2">
        <section class="card">
          <div class="card-titulo">Meta de {mesExtenso(r.meta.mes)} <button class="link text-xs font-normal" onclick={abrirMeta}>{r.meta.meta ? 'alterar' : 'definir'}</button></div>
          <div class="p-4 text-[13px]">
            {#if r.meta.meta}
              <div class="flex items-baseline justify-between">
                <a class="text-2xl font-semibold tabular-nums hover:text-acento" href="#/propostas?status=aceita" title="As propostas aceitas">{moeda(r.meta.vendido)}</a>
                <span class="text-texto-2">de {moeda(r.meta.meta)} · {pct(r.meta.pct)}</span>
              </div>
              <div class="my-2 h-2 overflow-hidden rounded-full bg-superficie-2"><div class="h-2 rounded-full bg-acento" style="width: {Math.min(100, r.meta.pct)}%"></div></div>
              <p class="text-texto-2">Faltam <b>{moeda(r.meta.falta)}</b> · {r.meta.dias_uteis_restantes} dia(s) útil(eis) no mês.</p>
              {#if Number(r.meta.vendido) > 0}<p class="text-[12px] text-texto-3">Venda nova {moeda(Number(r.meta.vendido) - Number(r.meta.vendido_carteira))} · carteira (renovação, cliente antigo) {moeda(r.meta.vendido_carteira)}</p>{/if}
              {#if Number(r.meta.falta) > 0}
                <div class="mt-3 grid grid-cols-4 gap-2 text-center">
                  {#each [['Abordagens', r.meta.abordagens_necessarias], ['Conversas', r.meta.conversas_necessarias], ['Propostas', r.meta.propostas_necessarias], ['Negócios', r.meta.negocios_necessarios]] as [rot, n] (rot)}
                    <div class="rounded-[2px] bg-superficie-2 px-2 py-2"><div class="text-lg font-semibold tabular-nums">{n}</div><div class="text-[11px] text-texto-3">{rot}</div></div>
                  {/each}
                </div>
                <details class="mt-2 text-[12px] text-texto-2"><summary class="cursor-pointer">Como o Eng chegou nisso</summary>
                  <ul class="mt-1 list-disc space-y-0.5 pl-5">{#each r.meta.explicacao as e, i (i)}<li>{e}</li>{/each}</ul>
                </details>
              {/if}
            {:else}
              <p class="text-texto-2">Sem meta para este mês. Com a meta, o Eng calcula de trás para frente quantas abordagens, conversas e propostas você precisa.</p>
              <button class="btn btn-primario mt-3" onclick={abrirMeta}>Definir meta</button>
            {/if}
          </div>
        </section>

        <section class="card">
          <div class="card-titulo">Ritmo desta semana <span class="font-normal text-texto-3">desde {data(r.ritmo.semana_inicio)}</span></div>
          <div class="space-y-3 p-4 text-[13px]">
            <!-- 2.43 (F4-R08): cada número abre a lista dele -->
            {#each [['Abordagens', r.ritmo.abordagens, r.ritmo.abordagens_meta, '#/campanhas'], ['Propostas enviadas', r.ritmo.propostas, r.ritmo.propostas_meta, '#/propostas?status=enviada']] as [rot, v, m, href] (rot)}
              <div>
                <div class="flex justify-between"><a class="link" href={String(href)}>{rot}</a><span class="tabular-nums">{v}{Number(m) > 0 ? ` / ${m}` : ''}</span></div>
                <div class="mt-1 h-1.5 overflow-hidden rounded-full bg-superficie-2"><div class="h-1.5 rounded-full {Number(v) >= Number(m) ? 'bg-ok' : 'bg-alerta'}" style="width: {Number(m) > 0 ? barra(Number(v), Number(m)) : 0}%"></div></div>
              </div>
            {/each}
            <div class="grid grid-cols-3 gap-2 text-center text-[12px]">
              <a class="rounded-[2px] bg-superficie-2 py-2 hover:bg-acento-suave" href="#/agenda"><b class="block text-base">{r.ritmo.conversas}</b>visitas/reuniões</a>
              <a class="rounded-[2px] bg-superficie-2 py-2 hover:bg-acento-suave" href="#/propostas?status=aceita"><b class="block text-base">{r.ritmo.vendas}</b>vendas</a>
              <a class="rounded-[2px] bg-superficie-2 py-2 hover:bg-acento-suave" href="#/agenda"><b class="block text-base {r.ritmo.tarefas_atrasadas ? 'text-perigo' : ''}">{r.ritmo.tarefas_atrasadas}</b>tarefas atrasadas</a>
            </div>
          </div>
        </section>

        <section class="card">
          <div class="card-titulo">Previsão de vendas</div>
          <table class="tabela">
            <thead><tr><th>Janela</th><th class="num">Venda nova (funil)</th><th class="num">Renovações da carteira</th></tr></thead>
            <tbody>
              {#each r.previsao as j (j.dias)}
                <tr><td>{j.dias} dias</td><td class="num font-semibold">{moedaCurta(j.funil)}</td><td class="num">{moedaCurta(j.renovacoes)}</td></tr>
              {/each}
            </tbody>
          </table>
          <p class="px-4 py-2 text-[11px] text-texto-3">
            Funil: oportunidades abertas × chance do estágio{r.taxas.fechamento_historico ? ' ajustada pelo seu histórico' : ''}, fechando em ~{r.taxas.dias_para_fechar} dias.
            Renovações: o que vence na carteira na janela (entregue, sem "não renova").
            {#if Number(r.recorrente_mensal) > 0}Receita recorrente: {moedaCurta(r.recorrente_mensal)} por mês.{/if}
          </p>
        </section>

        <section class="card">
          <div class="card-titulo">De onde vêm as vendas <span class="font-normal text-texto-3">90 dias</span></div>
          <div class="grid gap-4 p-4 text-[12px] sm:grid-cols-2">
            <div>
              <div class="rotulo">Vendas fechadas</div>
              {#each r.vendas_por_origem as o (o.chave)}
                <div class="flex justify-between py-0.5"><span>{rotulo(ORIGENS_COMERCIAIS, o.chave)} <span class="text-texto-3">({o.quantidade})</span></span><span class="tabular-nums">{moedaCurta(o.valor)}</span></div>
              {:else}<p class="text-texto-3">Nenhuma venda ainda.</p>{/each}
            </div>
            <div>
              <div class="rotulo">Funil aberto</div>
              {#each r.abertas_por_origem as o (o.chave)}
                <div class="flex justify-between py-0.5"><span>{rotulo(ORIGENS_COMERCIAIS, o.chave)} <span class="text-texto-3">({o.quantidade})</span></span><span class="tabular-nums">{moedaCurta(o.valor)}</span></div>
              {:else}<p class="text-texto-3">Nada aberto.</p>{/each}
              {#if r.motivos_perda.length}
                <div class="rotulo mt-3">Por que perdeu</div>
                {#each r.motivos_perda as o (o.chave)}
                  <div class="flex justify-between py-0.5"><span>{rotulo(MOTIVOS_PERDA, o.chave)}</span><span>{o.quantidade}x</span></div>
                {/each}
              {/if}
            </div>
          </div>
        </section>
      </div>

      <NumerosPorCanal iniciais={r.canais} comMeta={!!r.meta.meta} />

      <section class="card mt-4">
        <div class="card-titulo">Pilotos rodando</div>
        {#if !r.pilotos.length}
          <p class="px-4 py-6 text-center text-[13px] text-texto-3">Nenhum piloto. Escolha a hipótese de maior prioridade em Mercado e rode um piloto de 25 empresas.</p>
        {:else}
          <table class="tabela">
            <thead><tr><th>Piloto</th><th class="num">Abordadas</th><th class="num">Resposta</th><th class="num">Propostas</th><th class="num">Fechadas</th><th>Prazo</th><th>Sugestão</th></tr></thead>
            <tbody>
              {#each r.pilotos as p (p.campanha_id)}
                <tr class="clicavel" onclick={() => ir(`/campanhas/${p.campanha_id}`)}>
                  <td><div class="font-medium">{p.codigo}</div><div class="text-[11px] text-texto-3">{p.nome}</div></td>
                  <td class="num">{p.placar.abordadas}/{Math.min(p.amostra, p.placar.leads)}</td>
                  <td class="num">{pct(p.placar.taxa_resposta_pct)} <span class="text-texto-3">/ {p.meta_resposta_pct}%</span></td>
                  <td class="num">{p.placar.propostas} <span class="text-texto-3">/ {p.meta_propostas}</span></td>
                  <td class="num">{p.placar.fechadas}</td>
                  <td>{relativo(p.prazo)}</td>
                  <td><Badge texto={rotulo(SUGESTOES_PILOTO, p.sugestao)} tom={tom(p.sugestao)} /></td>
                </tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </section>

      <section class="card mt-4">
        <div class="card-titulo">Melhores hipóteses <button class="link text-xs font-normal" onclick={() => (aba = 'mercado')}>mercado completo</button></div>
        {#if !r.hipoteses.length}
          <p class="px-4 py-6 text-center text-[13px] text-texto-3">Nenhuma hipótese. Comece pelos motivos de compra e segmentos, depois crie hipóteses (serviço × segmento).</p>
        {:else}
          <ul class="divide-y divide-borda">
            {#each r.hipoteses as h (h.id)}
              <li><a href="#/vendas/hipoteses/{h.id}" class="flex items-center gap-3 px-4 py-2 hover:bg-superficie-2">
                <span class="w-28 shrink-0 text-[12px] whitespace-nowrap text-texto-3">{h.codigo}</span>
                <span class="min-w-0 flex-1 truncate text-[13px]">{h.nome}</span>
                <Badge texto={rotulo(SITUACOES_HIPOTESE, h.situacao)} tom={tom(h.situacao)} />
                <span class="w-28 text-right text-[12px] tabular-nums">{moedaCurta(h.calculo.prioridade)}</span>
              </a></li>
            {/each}
          </ul>
        {/if}
      </section>
    {/if}
  {:else if aba === 'mercado'}
    {#if sug?.ativo}
      <div class="mb-3"><BarraProgresso p={sug} oncancelar={() => executar('mercado_sugerir_cancelar', {})} /></div>
    {:else if sug?.resultado && !sug.erro}
      <div class="mb-3 rounded-[2px] border border-ok/25 bg-ok-suave px-3 py-2 text-[13px]">{sug.resultado}. As sugestões aparecem com a marca "IA": abra, confira e aceite ou arquive.</div>
    {:else if sug?.erro}
      <div class="mb-3 rounded-[2px] border border-perigo/25 bg-perigo-suave px-3 py-2 text-[13px] text-perigo">{sug.erro}</div>
    {/if}
    <div class="mb-2 flex items-center justify-between text-[12px] text-texto-2">
      <span>Prioridade = tamanho × taxa esperada × ticket × confiança. Taxa pela força do melhor motivo (5 = 3%, 4 = 2%, 3 = 1%…); depois do piloto vale a taxa real.</span>
      <label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={abandonadas} onchange={carregar} /> mostrar abandonadas</label>
    </div>
    {#if !mercado}
      <Carregando />
    {:else if !mercado.length}
      <div class="card"><Vazio titulo="Nenhuma hipótese ainda" texto="Hipótese = um serviço seu para um segmento de empresas, por um motivo de compra. Ex.: projeto de forno para padarias de BH (exigência do alvará).">
        {#snippet acao()}<button class="btn btn-primario" onclick={() => (novaHipotese = true)}>Nova hipótese</button>{/snippet}
      </Vazio></div>
    {:else}
      <div class="card overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Hipótese</th><th>Situação</th><th class="num">Empresas</th><th class="num">Força</th><th class="num">Taxa</th><th class="num">Ticket</th><th class="num">Potencial</th><th class="num">Confiança</th><th class="num">Prioridade</th></tr></thead>
          <tbody>
            {#each mercado as h (h.id)}
              <tr class="clicavel" onclick={() => ir(`/vendas/hipoteses/${h.id}`)}>
                <td><div class="font-medium">{h.nome}{#if h.origem === 'ia'} <Badge texto="IA" tom="cinza" />{/if}</div><div class="text-[11px] text-texto-3">{h.codigo} · {h.servico_nome} · {h.segmento_nome}{h.pilotos_ativos ? ` · ${h.pilotos_ativos} piloto(s)` : ''}</div></td>
                <td><Badge texto={rotulo(SITUACOES_HIPOTESE, h.situacao)} tom={tom(h.situacao)} /></td>
                <td class="num">{h.calculo.tamanho === null ? 'medir' : inteiro(h.calculo.tamanho)}</td>
                <td class="num">{h.calculo.forca_max || '—'}</td>
                <td class="num">{pct(h.calculo.taxa_usada_pct, 2)}{h.calculo.taxa_e_real ? ' ✓' : ''}</td>
                <td class="num">{moedaCurta(h.calculo.ticket)}</td>
                <td class="num">{moedaCurta(h.calculo.potencial)}</td>
                <td class="num">{h.calculo.confianca}</td>
                <td class="num font-semibold">{moedaCurta(h.calculo.prioridade)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {:else if aba === 'motivos'}
    <p class="mb-2 text-[12px] text-texto-2">Por que alguém compra. Obrigação fiscalizada = 5, exigência de terceiro e evento = 4, ganho de dinheiro = 3, obrigação sem fiscalização = 2, “seria bom” = 1. Sem referência (norma, lei, contrato), obrigação vale no máximo 2.</p>
    {#if !motivos}
      <Carregando />
    {:else}
      <div class="card">
        <table class="tabela">
          <thead><tr><th class="num">Força</th><th>Motivo</th><th>Tipo</th><th>Referência</th><th>Serviços</th><th></th></tr></thead>
          <tbody>
            {#each motivos as m (m.id)}
              <tr class="clicavel" onclick={() => { motivoEditando = m; formMotivo = true; }}>
                <td class="num font-semibold">{m.forca}</td>
                <td>{m.descricao} {#if m.origem === 'sistema'}<Badge texto="base inicial" />{:else if m.origem === 'ia'}<Badge texto="sugerido pela IA" tom="cinza" />{/if}</td>
                <td class="text-[12px]">{TIPOS_MOTIVO[m.tipo]}</td>
                <td class="text-[12px] text-texto-2">{m.referencia ?? '—'}</td>
                <td class="num">{m.servicos.length}</td>
                <td><button class="btn btn-fantasma btn-sm" aria-label="Arquivar" onclick={(e) => { e.stopPropagation(); arquivarMotivo = m; confirmarArquivoMotivo = true; }}>✕</button></td>
              </tr>
            {:else}
              <tr><td colspan="6" class="py-6 text-center text-texto-3">Nenhum motivo.</td></tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {:else}
    <p class="mb-2 text-[12px] text-texto-2">Segmento = filtro salvo da base da Receita. Mede o tamanho do mercado e alimenta hipóteses e campanhas.</p>
    {#if !segmentos}
      <Carregando />
    {:else if !segmentos.length}
      <div class="card"><Vazio titulo="Nenhum segmento" texto="Ex.: padarias de BH, construtoras médias de MG, indústrias de alimentos com caldeira.">
        {#snippet acao()}<button class="btn btn-primario" onclick={() => ir('/campanhas/nova?modo=segmento')}>Novo segmento</button>{/snippet}
      </Vazio></div>
    {:else}
      <div class="card">
        <table class="tabela">
          <thead><tr><th>Segmento</th><th>Filtros</th><th class="num">Empresas</th><th></th></tr></thead>
          <tbody>
            {#each segmentos as s (s.id)}
              <tr>
                <td class="font-medium">{s.nome}</td>
                <td class="text-[12px] text-texto-2">{s.filtros.ufs.join(', ')} · {s.filtros.cnaes.map((c) => fmtCnae(c)).join(', ')}{s.filtros.palavras ? ` · “${s.filtros.palavras}”` : ''}{s.filtros.municipios.length ? ` · ${s.filtros.municipios.length} cidade(s)` : ''}</td>
                <td class="num">{#if tamanhos[s.id] !== undefined}{typeof tamanhos[s.id] === 'number' ? inteiro(Number(tamanhos[s.id])) : tamanhos[s.id]}{:else}<button class="link text-[12px]" onclick={() => medirSegmento(s)}>medir</button>{/if}</td>
                <td class="text-right whitespace-nowrap">
                  <button class="btn btn-sm" onclick={() => ir(`/campanhas/nova?segmento=${s.id}`)}>Campanha</button>
                  <button class="btn btn-sm" onclick={() => ir(`/campanhas/nova?modo=segmento&editar=1&segmento=${s.id}`)}>Editar</button>
                  <button class="btn btn-fantasma btn-sm" aria-label="Arquivar" onclick={() => { arquivarSegmento = s; confirmarArquivoSegmento = true; }}>✕</button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}
</div>

<FormHipotese bind:aberto={novaHipotese} onsalvo={(h) => ir(`/vendas/hipoteses/${h.id}`)} />

<Modal bind:aberto={sugerirAberto} titulo="Mapa de mercado com a IA" largura="max-w-lg" onenviar={sugerir}>
  <p class="mb-3 text-[13px] text-texto-2">Para cada serviço, a IA propõe motivos de compra (com a norma) e os tipos de empresa que mais compram. O Eng acha os CNAEs na base da Receita, cria as hipóteses, mede o tamanho e ranqueia. Tudo chega marcado como "IA" para você aceitar ou arquivar. Leva cerca de 1 minuto por serviço.</p>
  <div class="max-h-64 space-y-1 overflow-y-auto">
    {#each servicosSug as sv (sv.id)}
      <label class="flex items-center gap-2 text-[13px]"><input type="checkbox" checked={escolhidos.includes(sv.id)} onchange={() => (escolhidos = escolhidos.includes(sv.id) ? escolhidos.filter((x) => x !== sv.id) : [...escolhidos, sv.id])} />{sv.nome}</label>
    {/each}
  </div>
  {#snippet rodape()}
    <button class="btn" onclick={() => (sugerirAberto = false)}>Cancelar</button>
    <button class="btn btn-primario" disabled={!escolhidos.length} onclick={sugerir}>Sugerir para {escolhidos.length} serviço(s)</button>
  {/snippet}
</Modal>
<FormMotivo bind:aberto={formMotivo} motivo={motivoEditando} onsalvo={carregar} />
<Confirmar bind:aberto={confirmarArquivoMotivo} titulo="Arquivar motivo?" texto="Ele deixa de contar na força das hipóteses." rotulo="Arquivar" perigo onconfirmar={confirmarMotivo} />
<Confirmar bind:aberto={confirmarArquivoSegmento} titulo="Arquivar segmento?" texto="Hipóteses e campanhas que usam o segmento continuam." rotulo="Arquivar" perigo onconfirmar={confirmarSegmento} />

<FormModal bind:aberto={metaAberta} titulo="Meta de vendas do mês" largura="max-w-sm" form={formSalvarMeta} classe="">
  <div class="space-y-3">
    <Campo rotulo="Mês"><input class="input" type="month" bind:value={metaMes} /></Campo>
    <Campo rotulo="Meta (R$ em vendas fechadas)"><input class="input" inputmode="decimal" bind:value={metaValor} placeholder="Ex.: 30.000" /></Campo>
  </div>
</FormModal>
