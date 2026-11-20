<script lang="ts">
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import type { Campanha, Canal, DecisaoPiloto, EtapaLead, FiltroLead, GrupoDeErro, LeadLista, Piloto, Progresso, Servico, StatusCampanha, StatusValidacao, TomCampanha } from '$lib/tipos';
  import { CANAIS, ETAPAS_LEAD, PORTES, SITUACAO_VALIDACAO, STATUS_CAMPANHA, SUGESTOES_PILOTO, TOM_VALIDACAO, TONS_CAMPANHA, data, entradas, inteiro, pct, relativo, rotulo, telefone, tom, tomNota } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import CabecalhoFicha from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import Icone from '$lib/ui/Icone.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import StatusFila from '../StatusFila.svelte';
  import CadenciaCampanha from '../CadenciaCampanha.svelte';
  import PersonaCampanha from '../PersonaCampanha.svelte';
  import FiltrosLeads, { emUso, filtrosVazios, paraConsulta } from '../FiltrosLeads.svelte';
  import LoteLeads from '../LoteLeads.svelte';

  let { id }: { id: number } = $props();

  let c = $state<Campanha | null>(null);
  let leads = $state<LeadLista[] | null>(null);
  let total = $state(0);
  let etapa = $state<EtapaLead | ''>('');
  let texto = $state('');
  let ordem = $state('prioridade');
  let comErro = $state(false);
  let valFiltro = $state('');
  let pagina = $state(0);
  const POR_PAGINA = 50;
  let timer: ReturnType<typeof setTimeout> | undefined;

  let pil = $state<Piloto | null>(null);
  let decidir = $state(false);
  let decisao = $state<DecisaoPiloto | ''>('');
  let notasDecisao = $state('');

  async function carregar() {
    try {
      c = await chamar('campanha_ver', { id });
      pil = c.piloto ? await chamar('piloto_ver', { id }) : null;
    } catch (e) {
      tratarErro(e);
    }
    await carregarLeads();
  }
  // filtros a mais, a seleção do lote e os erros agrupados
  let av = $state(filtrosVazios());
  let mostrarFiltros = $state(false);
  let sel = $state<number[]>([]);
  let erroTipo = $state('');
  let erros = $state<GrupoDeErro[]>([]);
  const filtroAtual = $derived<FiltroLead>({
    campanha_id: id, etapa: etapa || null, texto: texto || null, ordem, com_erro: comErro, validacao: valFiltro || null,
    erro_tipo: erroTipo || null, ...paraConsulta(av),
  });
  const nFiltros = $derived(emUso(av));

  async function carregarLeads() {
    try {
      const r = await chamar('campanha_leads', { filtro: { ...filtroAtual, limite: POR_PAGINA, pagina } });
      leads = r.itens;
      total = r.total;
      if (comErro || erroTipo) erros = await chamar('campanha_erros', { id });
    } catch (e) {
      tratarErro(e);
    }
  }
  function refiltrar() {
    pagina = 0;
    sel = [];
    carregarLeads();
  }
  function limparFiltros() {
    av = filtrosVazios();
    erroTipo = '';
    refiltrar();
  }
  const naPagina = $derived((leads ?? []).map((l) => l.id));
  const paginaToda = $derived(naPagina.length > 0 && naPagina.every((x) => sel.includes(x)));
  function marcarPagina() {
    sel = paginaToda ? sel.filter((x) => !naPagina.includes(x)) : [...new Set([...sel, ...naPagina])];
  }
  function marcar(x: number) {
    sel = sel.includes(x) ? sel.filter((y) => y !== x) : [...sel, x];
  }
  onMount(() => {
    carregar();
    acompanharValidacao();
  });

  // ---- validação dos contatos em lote
  let sv = $state<StatusValidacao | null>(null);
  let timerVal: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(timerVal));
  async function acompanharValidacao(avisarFim = false) {
    clearTimeout(timerVal);
    try {
      sv = await chamar('validacao_status');
      if (sv.tarefa.ativo) timerVal = setTimeout(() => acompanharValidacao(true), 1000);
      else if (avisarFim) {
        if (sv.tarefa.erro) toast.erro(sv.tarefa.erro);
        else if (sv.tarefa.resultado) toast.ok(sv.tarefa.resultado);
        carregar();
      }
    } catch {
      /* sem banco */
    }
  }
  async function validarContatos(todos = false) {
    const r = await executar('campanha_validar', { id, todos });
    if (r) acompanharValidacao(true);
  }
  function filtrarValidacao(x: string) {
    valFiltro = valFiltro === x ? '' : x;
    refiltrar();
  }
  const filtrar = () => { clearTimeout(timer); pagina = 0; sel = []; timer = setTimeout(carregarLeads, 200); };

  function escolherEtapa(e: EtapaLead | '', erro = false) {
    etapa = e;
    comErro = erro;
    erroTipo = '';
    ordem = e === 'pesquisado' || e === 'mensagens' || e === 'aprovado' ? 'nota' : 'prioridade';
    refiltrar();
  }
  function verErro(g: string) {
    erroTipo = erroTipo === g ? '' : g;
    comErro = false;
    etapa = '';
    refiltrar();
  }

  async function status(s: StatusCampanha) {
    const r = await executar('campanha_status', { id, status: s }, s === 'ativa' ? 'Campanha retomada' : s === 'pausada' ? 'Campanha pausada' : 'Campanha concluída');
    if (r) c = r;
  }
  async function enviarEmails() {
    const r = await executar('email_enfileirar_campanha', { id });
    if (r) {
      const partes = [`${r.enfileirados} e-mail(s) na fila`];
      if (r.sem_email) partes.push(`${r.sem_email} sem e-mail`);
      if (r.sem_mensagem) partes.push(`${r.sem_mensagem} sem mensagem de e-mail`);
      if (r.ja_na_fila) partes.push(`${r.ja_na_fila} já enviados/na fila`);
      if (r.bloqueados) partes.push(`${r.bloqueados} bloqueados`);
      if (r.contato_invalido) partes.push(`${r.contato_invalido} com e-mail descartado na validação (contador, inválido ou empresa fechada)`);
      toast.ok(partes.join(' · ') + '. Saem no ritmo configurado.');
      carregar();
    }
  }
  async function novosLeads() {
    const r = await executar('campanha_atualizar_leads', { id });
    if (r) {
      executar('fila_ligar', {});
      carregar();
      toast.ok(r.novos ? `${inteiro(r.novos)} empresas novas entraram na campanha` : 'Nenhuma empresa nova com estes filtros');
    }
  }
  let arquivar = $state(false);
  async function confirmarArquivo() {
    if (await executar('campanha_arquivar', { id }, 'Campanha arquivada')) ir('/campanhas');
  }

  async function confirmarDecisao() {
    if (!decisao) return;
    const r = await executar('piloto_decidir', { id, decisao, notas: notasDecisao || null }, 'Decisão registrada');
    if (r) {
      decidir = false;
      if (r.campanha_nova_id) {
        toast.ok('Campanha completa criada');
        ir(`/campanhas/${r.campanha_nova_id}`);
      } else carregar();
    }
  }
  const formConfirmarDecisao = new Formulario(confirmarDecisao);

  // ---- edição
  let editar = $state(false);
  let servicos = $state<Servico[]>([]);
  type Mod = { assunto: string; texto: string };
  let d = $state({ nome: '', servico_id: '' as string | number, oferta: '', gancho: '', canais: [] as Canal[], tom: 'consultivo' as TomCampanha, nota_propria: false, nota_minima: 50,
    usar_ia_pesquisa: true, usar_ia_mensagens: true, modelos: {} as Record<string, Mod> });
  function abrirEdicao() {
    if (!c) return;
    const mods: Record<string, Mod> = {};
    for (const k of Object.keys(CANAIS)) mods[k] = { assunto: c.modelos?.[k]?.assunto ?? '', texto: c.modelos?.[k]?.texto ?? '' };
    d = { nome: c.nome, servico_id: c.servico_id ?? '', oferta: c.oferta ?? '', gancho: c.gancho ?? '', canais: [...c.canais], tom: c.tom, nota_propria: c.nota_minima !== null, nota_minima: c.nota_minima_efetiva,
      usar_ia_pesquisa: c.usar_ia_pesquisa, usar_ia_mensagens: c.usar_ia_mensagens, modelos: mods };
    chamar('servico_listar').then((s) => (servicos = s)).catch(() => {});
    editar = true;
  }
  async function salvarEdicao() {
    const r = await executar('campanha_editar', {
      id,
      dados: { nome: d.nome, filtros: c?.filtros, servico_id: d.servico_id ? Number(d.servico_id) : null, oferta: d.oferta || null, gancho: d.gancho || null, canais: d.canais, tom: d.tom, nota_minima: d.nota_propria ? Number(d.nota_minima) : null,
        usar_ia_pesquisa: d.usar_ia_pesquisa, usar_ia_mensagens: d.usar_ia_mensagens,
        modelos: Object.fromEntries(Object.entries(d.modelos).filter(([k, m]) => d.canais.includes(k as Canal) && m.texto.trim()).map(([k, m]) => [k, { assunto: m.assunto || null, texto: m.texto }])) },
    }, 'Campanha atualizada');
    if (r) {
      editar = false;
      carregar();
    }
  }
  const formSalvarEdicao = new Formulario(salvarEdicao);

  const etapas = $derived<{ id: EtapaLead | ''; rotulo: string; n: number }[]>(c ? [
    { id: '', rotulo: 'Todos', n: c.numeros.total },
    { id: 'novo', rotulo: 'Na fila', n: c.numeros.novo + c.numeros.pesquisando },
    { id: 'pesquisado', rotulo: 'Pesquisados', n: c.numeros.pesquisado },
    { id: 'mensagens', rotulo: 'Mensagens prontas', n: c.numeros.mensagens },
    { id: 'aprovado', rotulo: 'Aprovados', n: c.numeros.aprovado },
    { id: 'contatado', rotulo: 'Contatados', n: c.numeros.contatado },
    { id: 'convertido', rotulo: 'Convertidos', n: c.numeros.convertido },
    { id: 'descartado', rotulo: 'Descartados', n: c.numeros.descartado },
  ] : []);
</script>

<div class="w-full px-6 py-5">
  {#if !c}
    <Carregando />
  {:else}
    <!-- 2.43 (F4-R06): o cabeçalho comum das fichas. As ações continuam as mesmas: a principal é
         enviar os e-mails dos aprovados (quando há) ou retomar a campanha pausada; Pausar e Editar ficam
         à vista; buscar novas empresas e arquivar vão para o menu "…" -->
    {@const cc = c}
    {@const enviarPrincipal = c.canais.includes('email') && c.numeros.aprovado > 0}
    <CabecalhoFicha caminho={[{ rotulo: 'Campanhas', href: '#/campanhas' }, { rotulo: c.nome }]}
      codigo={c.codigo} titulo={c.nome} situacao={{ texto: rotulo(STATUS_CAMPANHA, c.status), tom: tom(c.status) }}
      principal={enviarPrincipal ? { rotulo: `Enviar e-mails dos aprovados (${c.numeros.aprovado})`, acao: enviarEmails }
        : c.status !== 'ativa' ? { rotulo: 'Retomar', acao: () => status('ativa') } : undefined}
      acoes={[
        ...(c.piloto ? [] : [{ rotulo: 'Buscar novas empresas', acao: novosLeads }]),
        { rotulo: 'Arquivar a campanha', perigo: true, acao: () => (arquivar = true) },
      ]}>
      {#snippet detalhe()}
        {#if cc.piloto}<Badge texto="piloto" tom="cinza" />{/if}
        {#if cc.hipotese_codigo}<a class="link" href="#/vendas/hipoteses/{cc.hipotese_id}">{cc.hipotese_codigo}</a>{/if}
        <span>criada em {data(cc.criado_em)}</span>
      {/snippet}
      {#snippet botoes()}
        {#if cc.status === 'ativa'}
          <button class="btn" onclick={() => status('pausada')}><Icone nome="pausa" tamanho={13} />Pausar</button>
        {:else if enviarPrincipal}
          <button class="btn" onclick={() => status('ativa')}><Icone nome="play" tamanho={13} />Retomar</button>
        {/if}
        <button class="btn" onclick={abrirEdicao}><Icone nome="editar" tamanho={13} />Editar</button>
      {/snippet}
      {#snippet abaixo()}
        <p class="sub">
          {cc.filtros.ufs.join(', ')}{cc.filtros.municipios.length ? ` · ${cc.filtros.municipios.length} cidade(s)` : ''}
          · {cc.servico_nome ?? ''}{cc.servico_nome && cc.oferta ? ' — ' : ''}{cc.oferta ?? ''}
          · {cc.canais.map((k) => CANAIS[k]).join(', ')} · tom {TONS_CAMPANHA[cc.tom]?.toLowerCase()} · mensagens a partir da nota {cc.nota_minima_efetiva}
          · {cc.usar_ia_pesquisa || cc.usar_ia_mensagens ? 'com IA' : 'sem IA'}{cc.modelos && Object.keys(cc.modelos).length ? ` · modelos: ${Object.keys(cc.modelos).map((k) => CANAIS[k as Canal]).join(', ')}` : ''}
        </p>
      {/snippet}
    </CabecalhoFicha>

    {#if pil}
      {@const p = pil.placar}
      <section class="card mb-4">
        <div class="card-titulo">
          Placar do piloto
          <span class="font-normal text-texto-3">amostra {pil.amostra} · decidir até {data(pil.prazo)} ({relativo(pil.prazo)})</span>
        </div>
        <div class="grid grid-cols-3 gap-px bg-borda sm:grid-cols-7">
          {#each [['Abordadas', `${p.abordadas}/${Math.min(pil.amostra, p.leads)}`], ['Responderam', String(p.responderam)], ['Resposta', pct(p.taxa_resposta_pct)], ['Conversas', String(p.conversas)], ['Propostas', `${p.propostas}/${pil.meta_propostas}`], ['Fechadas', String(p.fechadas)], ['Recusas', String(p.recusas)]] as [r, v] (r)}
            <div class="bg-superficie px-3 py-2"><div class="text-[11px] text-texto-3">{r}</div><div class="text-lg font-semibold tabular-nums">{v}</div></div>
          {/each}
        </div>
        <div class="flex flex-wrap items-center gap-3 px-4 py-3 text-[13px]">
          <span>Meta: {pil.meta_resposta_pct}% de resposta e {pil.meta_propostas} proposta(s).</span>
          <Badge texto={`Sugestão: ${rotulo(SUGESTOES_PILOTO, pil.sugestao)}`} tom={tom(pil.sugestao)} />
          <span class="text-texto-2">{pil.motivo_sugestao}</span>
          {#if c.status === 'ativa'}
            <span class="ml-auto flex gap-2">
              {#each [['escalar', 'Escalar'], ['ajustar', 'Ajustar'], ['abandonar', 'Abandonar']] as [k, r] (k)}
                <button class="btn btn-sm {pil.sugestao === k ? 'btn-primario' : ''}" onclick={() => { decisao = k as DecisaoPiloto; notasDecisao = ''; decidir = true; }}>{r}</button>
              {/each}
            </span>
          {/if}
        </div>
      </section>
    {/if}

    <PersonaCampanha campanhaId={id} personaId={c.persona_id} personaNome={c.persona_nome} onsalvo={carregar} />
    <CadenciaCampanha campanhaId={id} cadencia={c.cadencia} onsalvo={carregar} />

    <div class="mb-4"><StatusFila onmudou={carregar} /></div>

    {@const n = c.numeros}
    {@const pesquisados = n.total - n.novo - n.pesquisando - n.descartado}
    <section class="card mb-4">
      <div class="flex flex-wrap items-center gap-2 px-4 py-3 text-[13px]">
        <span class="font-medium">Contatos validados</span>
        <span class="text-texto-2 tabular-nums">{inteiro(n.validados)} de {inteiro(Math.max(pesquisados, n.validados))}</span>
        {#each [['confirmado', n.val_confirmado], ['divergente', n.val_divergente], ['sem_confirmacao', n.val_sem_confirmacao], ['problema', n.val_problema], ['pendente', Math.max(pesquisados - n.validados, 0)]] as [k, q] (k)}
          {#if q}
            <button class="rounded-full border px-2 py-0.5 text-[12px] {valFiltro === k ? 'border-acento bg-acento-suave text-acento' : 'border-borda hover:border-acento/40'}"
              onclick={() => filtrarValidacao(String(k))} title="Mostrar só estes">
              {k === 'problema' ? 'Sem contato bom / fechada' : SITUACAO_VALIDACAO[k]} <b class="tabular-nums">{inteiro(Number(q))}</b>
            </button>
          {/if}
        {/each}
        <span class="ml-auto flex items-center gap-2">
          {#if sv?.tarefa.ativo}
            <span class="text-[12px] text-texto-2">Validando… {sv.tarefa.feito}/{sv.tarefa.total}</span>
            <button class="btn btn-sm btn-fantasma" onclick={() => executar('campanha_validar_cancelar', {}).then(() => acompanharValidacao(true))}>Parar</button>
          {:else}
            <button class="btn btn-sm" onclick={() => validarContatos(false)} title="Confere os contatos da Receita com o site e a busca{sv?.maps_configurado ? '; o Google Maps só para quem passa da nota mínima ou já tem mensagens' : ''}">Validar os pendentes</button>
            {#if n.validados}<button class="btn btn-sm btn-fantasma" onclick={() => validarContatos(true)}>Validar todos de novo</button>{/if}
          {/if}
        </span>
      </div>
      {#if sv && !sv.tarefa.ativo}
        <p class="border-t border-borda px-4 py-1.5 text-[11px] text-texto-3">
          {sv.maps_configurado ? `Google Maps: ${sv.maps_uso_mes}/${sv.maps_limite_mes} consultas neste mês${sv.maps_automatico ? ' (consultado sozinho para quem passa da nota mínima)' : ''}.` : 'Sem chave do Google Maps: a validação usa o site, a busca e a base da Receita.'}
          Os e-mails em lote só saem para contatos que não foram descartados.
        </p>
      {/if}
    </section>

    <div class="mb-3 flex flex-wrap gap-1.5">
      {#each etapas as e (e.id)}
        <button class="rounded-[2px] border px-3 py-1.5 text-[12px] transition-colors {etapa === e.id && !comErro ? 'border-acento bg-acento-suave text-acento' : 'border-borda bg-superficie hover:border-acento/40'}"
          onclick={() => escolherEtapa(e.id)}>
          {e.rotulo} <b class="ml-1 tabular-nums">{inteiro(e.n)}</b>
        </button>
      {/each}
      {#if c.numeros.com_erro}
        <button class="rounded-[2px] border px-3 py-1.5 text-[12px] {comErro ? 'border-perigo bg-perigo-suave text-perigo' : 'border-perigo/30 text-perigo'}" onclick={() => escolherEtapa('', true)}>
          Com erro <b class="ml-1">{c.numeros.com_erro}</b>
        </button>
      {/if}
    </div>

    {#if (comErro || erroTipo) && erros.length}
      <section class="card mb-3">
        <div class="card-titulo">Erros da fila por motivo <span class="font-normal text-texto-3">clique para ver só aquele grupo; depois "Pesquisar de novo" na barra</span></div>
        <ul class="divide-y divide-borda text-[12px]">
          {#each erros as g (g.grupo)}
            <li class="flex items-center gap-3 px-4 py-1.5 {erroTipo === g.grupo ? 'bg-perigo-suave' : ''}">
              <button class="link text-left" onclick={() => verErro(g.grupo)} title={g.exemplo}>{g.grupo || '(sem descrição)'}</button>
              <span class="ml-auto tabular-nums text-texto-2">{inteiro(g.n)} lead(s){g.parados ? ` · ${inteiro(g.parados)} parados` : ''}</span>
            </li>
          {/each}
        </ul>
      </section>
    {/if}

    <div class="card">
      <div class="flex flex-wrap items-center gap-3 border-b border-borda px-3 py-2">
        <input class="input max-w-xs" placeholder="Nome, cidade ou CNPJ…" bind:value={texto} oninput={filtrar} />
        <select class="input w-56" bind:value={ordem} onchange={carregarLeads}>
          <option value="prioridade">Mais chance primeiro</option>
          <option value="nota">Maior nota</option>
          <option value="recentes">Atualizados agora</option>
          <option value="nome">Nome</option>
          <option value="cidade">Cidade</option>
        </select>
        <button class="btn btn-sm {nFiltros ? 'btn-primario' : ''}" onclick={() => (mostrarFiltros = !mostrarFiltros)}>
          <Icone nome="funil" tamanho={13} />Filtros{nFiltros ? ` (${nFiltros})` : ''}
        </button>
        {#if nFiltros || erroTipo}<button class="link text-[12px]" onclick={limparFiltros}>Limpar filtros</button>{/if}
        {#if c.numeros.abaixo_nota && etapa === 'pesquisado'}
          <span class="text-[12px] text-texto-3">{inteiro(c.numeros.abaixo_nota)} abaixo da nota mínima (sem mensagens)</span>
        {/if}
        <span class="ml-auto text-[12px] text-texto-3">{inteiro(total)} lead(s)</span>
      </div>
      {#if mostrarFiltros}<FiltrosLeads bind:valor={av} onmudou={refiltrar} />{/if}
      <LoteLeads campanhaId={id} filtro={filtroAtual} {total} bind:ids={sel} onfeito={carregar} onvalidar={() => acompanharValidacao(true)} />
      {#if !leads}
        <Carregando />
      {:else if !leads.length}
        <Vazio titulo="Nenhum lead aqui" texto={etapa === 'mensagens' ? 'Assim que a IA terminar a pesquisa dos primeiros leads, as mensagens aparecem aqui.' : 'Mude o filtro acima.'} />
      {:else}
        <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th class="w-8"><input type="checkbox" checked={paginaToda} onchange={marcarPagina} title="Marcar os desta página" /></th><th>Empresa</th><th>Cidade</th><th>Porte</th><th>Contato</th><th>Etapa</th><th class="num">Chance</th><th class="num">Nota</th></tr></thead>
          <tbody>
            {#each leads as l (l.id)}
              <tr class="clicavel {sel.includes(l.id) ? 'bg-acento-suave' : ''}" onclick={() => ir(`/leads/${l.id}`)}>
                <td onclick={(e) => e.stopPropagation()}><input type="checkbox" checked={sel.includes(l.id)} onchange={() => marcar(l.id)} /></td>
                <td>
                  <div class="font-medium">{l.nome_fantasia || l.razao_social}</div>
                  <div class="max-w-md truncate text-[11px] text-texto-3">{l.cnae_descricao ?? ''}{l.site ? ' · ' + l.site.replace(/^https?:\/\//, '').replace(/\/$/, '') : ''}</div>
                </td>
                <td>{l.cidade ?? '—'}{l.uf ? '/' + l.uf : ''}</td>
                <td class="text-[12px]">{rotulo(PORTES, l.porte)}</td>
                <td class="text-[12px]">
                  {l.telefone1 ? telefone(l.telefone1) : ''}{l.email ? (l.telefone1 ? ' · ' : '') + l.email : ''}{!l.telefone1 && !l.email ? '—' : ''}
                  {#if l.validacao}<div><Badge texto={SITUACAO_VALIDACAO[l.validacao] ?? l.validacao} tom={TOM_VALIDACAO[l.validacao] ?? 'cinza'} /></div>{/if}
                </td>
                <td>
                  <Badge texto={rotulo(ETAPAS_LEAD, l.etapa)} tom={tom(l.etapa)} />
                  {#if l.erro && l.tentativas >= 3}<span class="ml-1 text-[11px] text-perigo" title={l.erro}>erro</span>{/if}
                  {#if l.urgente}<span class="ml-1 text-[11px] text-acento" title="Na frente da fila">urgente</span>{/if}
                </td>
                <td class="num text-texto-2">{l.prioridade}</td>
                <td class="num">{#if l.nota !== null}<Badge texto={String(l.nota)} tom={tomNota(l.nota, c.nota_minima_efetiva)} />{:else}—{/if}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        </div>
        {#if total > POR_PAGINA}
          <div class="flex items-center justify-between border-t border-borda px-3 py-2 text-[12px]">
            <button class="btn btn-sm" disabled={pagina === 0} onclick={() => { pagina -= 1; carregarLeads(); }}>Anterior</button>
            <span>Página {pagina + 1} de {Math.ceil(total / POR_PAGINA)}</span>
            <button class="btn btn-sm" disabled={(pagina + 1) * POR_PAGINA >= total} onclick={() => { pagina += 1; carregarLeads(); }}>Próxima</button>
          </div>
        {/if}
      {/if}
    </div>
  {/if}
</div>

<Confirmar bind:aberto={arquivar} titulo="Arquivar esta campanha?" texto="Ela sai da lista e da fila. Leads convertidos continuam nas empresas e no funil." rotulo="Arquivar" perigo onconfirmar={confirmarArquivo} />

<FormModal bind:aberto={editar} titulo="Editar campanha" form={formSalvarEdicao} classe="">
  <div class="grade-form">
    <Campo rotulo="Nome" classe="inteiro"><input class="input" bind:value={d.nome} /></Campo>
    <Campo rotulo="Serviço do catálogo" classe="inteiro">
      <select class="input" bind:value={d.servico_id}>
        <option value="">— nenhum —</option>
        {#each servicos as s (s.id)}<option value={s.id}>{s.nome}</option>{/each}
      </select>
    </Campo>
    <Campo rotulo="O que vai oferecer" classe="inteiro"><textarea class="input" rows="2" bind:value={d.oferta}></textarea></Campo>
    <Campo rotulo="Argumento / gancho" classe="inteiro"><textarea class="input" rows="2" bind:value={d.gancho}></textarea></Campo>
    <div class="inteiro flex flex-wrap gap-3 text-[13px]">
      {#each entradas(CANAIS) as [k, v] (k)}
        <label class="flex items-center gap-1.5"><input type="checkbox" checked={d.canais.includes(k)} onchange={() => (d.canais = d.canais.includes(k) ? d.canais.filter((x) => x !== k) : [...d.canais, k])} />{v}</label>
      {/each}
    </div>
    <Campo rotulo="Tom">
      <select class="input" bind:value={d.tom}>{#each entradas(TONS_CAMPANHA) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
    </Campo>
    <div>
      <label class="rotulo flex items-center gap-2"><input type="checkbox" bind:checked={d.nota_propria} /> Nota mínima própria</label>
      {#if d.nota_propria}<div class="flex items-center gap-2"><input type="range" min="0" max="100" step="5" bind:value={d.nota_minima} /><b>{d.nota_minima}</b></div>{/if}
    </div>
    <div class="inteiro flex flex-wrap gap-4 text-[13px]">
      <label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={d.usar_ia_pesquisa} /> IA lê a pesquisa</label>
      <label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={d.usar_ia_mensagens} /> IA escreve as mensagens</label>
    </div>
    {#each d.canais as k (k)}
      <Campo rotulo={`Modelo — ${CANAIS[k]}`} classe="inteiro">
        {#if k === 'email'}<input class="input mb-1" bind:value={d.modelos[k].assunto} placeholder="Assunto" />{/if}
        <textarea class="input" rows="3" bind:value={d.modelos[k].texto} placeholder="Use {'{primeiro_nome}'}, {'{empresa}'}, {'{cidade}'}, {'{servico}'}, {'{remetente}'}…"></textarea>
      </Campo>
    {/each}
    <p class="inteiro text-[11px] text-texto-3">Mudanças valem para os próximos leads processados. Os filtros de quem procurar não mudam depois de criada (crie outra campanha).</p>
  </div>
</FormModal>

<FormModal bind:aberto={decidir} titulo={`Decisão do piloto: ${rotulo(SUGESTOES_PILOTO, decisao).toLowerCase()}`} largura="max-w-md" form={formConfirmarDecisao} rotulo="Confirmar" classe="">
  <p class="mb-3 text-[13px] text-texto-2">
    {#if decisao === 'escalar'}A hipótese fica validada, a taxa real do piloto passa a valer no ranking e o Eng cria a campanha completa (sem quem já foi abordado).
    {:else if decisao === 'ajustar'}A hipótese fica para ajustar (mensagem, canal ou segmento). Crie outro piloto quando tiver a nova versão.
    {:else}A hipótese é abandonada e sai do ranking. Fica registrado o porquê.{/if}
  </p>
  <Campo rotulo="Notas (o que aprendeu)"><textarea class="input min-h-20" bind:value={notasDecisao}></textarea></Campo>
</FormModal>
