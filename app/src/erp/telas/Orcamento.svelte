<script lang="ts">
  // Um orçamento (`id` vazio = novo): cliente, opções e itens com o preço pela margem e impostos, os
  // textos da proposta e as ações do status (enviar, aceite, recusa, revisão, descartar). Só o
  // rascunho se edita; o resto mostra o que foi feito. A conta vem do servidor enquanto você edita
  // (`orcamento_calcular`); as regras ficam em `eng-erp-orcamento`.
  import { onMount, untrack } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { Contato, DadosOrcamento, Envio, OrcamentoCompleto, ResumoParceiro, ResumoServico, TotaisOpcao } from '../gerado/api';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import EnvioModal from './orcamento/EnvioModal.svelte';
  import ItensOpcao from './orcamento/ItensOpcao.svelte';
  import Proposta from './orcamento/Proposta.svelte';
  import RespostaModal from './orcamento/RespostaModal.svelte';
  import ResumoOpcao from './orcamento/ResumoOpcao.svelte';
  import { CANAIS, MOTIVOS, STATUS } from './orcamento/comum';
  import SugestaoTexto from '../ui/SugestaoTexto.svelte';
  import ProjetoDe from '../ui/ProjetoDe.svelte';
  import DocumentosDe from '../ui/DocumentosDe.svelte';

  // `projeto` (1.2): o orçamento novo nasce do projeto — o cliente vem dele e, ao salvar, fica ligado
  let { id, projeto }: { id?: number; projeto?: number } = $props();

  let o = $state<OrcamentoCompleto | null>(null);
  let d = $state<DadosOrcamento | null>(null);
  let totais = $state<TotaisOpcao[]>([]);
  let clientes = $state<ResumoParceiro[]>([]);
  let contatos = $state<Contato[]>([]);
  let servicos = $state<ResumoServico[]>([]);
  let aba = $state('0');
  let verProposta = $state(false);
  let envio = $state<Envio | null>(null);
  let verEnvio = $state(false);
  let resposta = $state<'aceite' | 'recusa' | null>(null);
  let confirmar = $state<'descartar' | 'revisar' | null>(null);
  // o contrato feito deste orçamento (quando aceito)
  let contrato = $state<{ id: number; codigo: string } | null>(null);
  // a OS feita direto deste orçamento (serviço avulso, sem contrato)
  let ordem = $state<{ id: number; codigo: string } | null>(null);

  const editavel = $derived(!o || o.status === 'rascunho');

  onMount(async () => {
    try {
      [clientes, servicos] = await Promise.all([chamar('parceiro_listar', { papel: 'cliente' }), chamar('servico_listar')]);
      if (id) aplicar(await chamar('orcamento_ver', { id }));
      else {
        d = await chamar('orcamento_novo');
        if (projeto) {
          const p = await chamar('projeto_ver', { id: projeto });
          d.parceiro_id = p.resumo.dados.parceiro_id;
          d.titulo = p.resumo.dados.titulo;
        }
      }
    } catch (e) {
      tratarErro(e);
    }
  });
  function aplicar(r: OrcamentoCompleto) {
    o = r;
    if (r.status === 'aceito')
      chamar('contrato_listar', { orcamento_id: r.id })
        .then((l) => (contrato = l.find((x) => x.status !== 'cancelado') ?? null))
        .catch(() => {});
    if (r.status === 'aceito')
      chamar('os_listar', { orcamento_id: r.id })
        .then((l) => (ordem = l.find((x) => x.status !== 'cancelada') ?? null))
        .catch(() => {});
    d = $state.snapshot(r.dados);
    totais = r.totais;
  }

  // os contatos do cliente escolhido (para o "aos cuidados de")
  $effect(() => {
    const p = d?.parceiro_id;
    if (!p) return;
    untrack(async () => {
      try {
        contatos = (await chamar('parceiro_ver', { id: p })).dados.contatos;
      } catch {
        contatos = [];
      }
    });
  });

  // a conta acompanha a edição: pergunta ao servidor 400 ms depois da última mudança
  let espera: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const atual = d && editavel ? JSON.stringify(d) : null;
    if (!atual) return;
    clearTimeout(espera);
    espera = setTimeout(() => untrack(() => chamar('orcamento_calcular', { dados: JSON.parse(atual) }).then((t) => (totais = t)).catch(() => {})), 400);
  });

  const form = new Formulario(async () => {
    if (!d) return;
    const r = await chamar('orcamento_salvar', { id: o?.id ?? null, dados: d });
    toast.ok(o ? 'Orçamento salvo' : `Orçamento ${r.codigo} criado`);
    // novo dentro do projeto: liga ao projeto (o contrato e as OS que vierem dele entram junto)
    if (!o && projeto) await chamar('projeto_ligar', { id: projeto, tipo: 'orcamento', alvo_id: r.id }).catch(tratarErro);
    if (!o) ir(`/orcamentos/${r.id}`);
    else aplicar(r);
  });

  /** Salva o rascunho (se mudou) e marca como enviado; abre a mensagem pronta. */
  async function enviar() {
    if (!o) return;
    if (editavel) await form.enviar();
    if (form.erro) return;
    const r = await executar('orcamento_enviar', { id: o.id });
    if (!r) return;
    aplicar(r.orcamento);
    envio = r;
    verEnvio = true;
  }
  async function revisar() {
    const r = await executar('orcamento_revisar', { id: o!.id }, 'Revisão aberta: edite e mande de novo');
    if (r) ir(`/orcamentos/${r.id}`);
  }
  async function descartar() {
    if (await executar('orcamento_arquivar', { id: o!.id }, 'Rascunho descartado')) ir('/orcamentos');
  }
  function novaOpcao() {
    if (!d) return;
    const base = d.opcoes[Number(aba)] ?? d.opcoes[0];
    if (d.opcoes.length === 1 && !d.opcoes[0].nome) d.opcoes[0].nome = 'Opção 1';
    d.opcoes.push({ nome: `Opção ${d.opcoes.length + 1}`, recomendada: false, itens: $state.snapshot(base.itens) });
    aba = String(d.opcoes.length - 1);
  }
  function tirarOpcao(i: number) {
    d?.opcoes.splice(i, 1);
    aba = '0';
  }
  const abas = $derived((d?.opcoes ?? []).map((x, i) => ({ id: String(i), rotulo: (x.nome || 'Itens') + (x.recomendada ? ' ★' : '') })));
</script>

<div class="w-full px-6 py-5">
  <div class="mb-3"><a class="link text-[13px]" href="#/orcamentos">← Orçamentos</a></div>
  {#if !d}
    <Carregando />
  {:else}
    <div class="mb-4 flex flex-wrap items-center gap-2">
      <h1 class="text-lg font-semibold">{o ? `${o.codigo} · Rev.${o.revisao}` : 'Novo orçamento'}</h1>
      {#if o}<Badge texto={STATUS[o.status][0]} tom={STATUS[o.status][1]} />{/if}
      {#if o?.vencido}<Badge texto="vencido" tom="amarelo" />{/if}
      <div class="ml-auto flex flex-wrap gap-2">
        {#if o}<button class="btn" onclick={() => (verProposta = true)}>Proposta</button>{/if}
        {#if o?.status === 'aceito' && !contrato && !ordem}
          <a class="btn" href={`#/os/do-orcamento/${o.id}`} title="Serviço avulso, sem contrato">Gerar OS</a>
          <a class="btn btn-ok" href={`#/contratos/do-orcamento/${o.id}`}>Gerar contrato</a>
        {/if}
        {#if o && (o.status === 'rascunho' || o.status === 'enviado')}
          <button class="btn" onclick={enviar}>{o.status === 'enviado' ? 'Mandar de novo' : 'Enviar'}</button>
          <button class="btn btn-ok" onclick={() => (resposta = 'aceite')}>Aceitou</button>
          <button class="btn" onclick={() => (resposta = 'recusa')}>Recusou</button>
        {/if}
        {#if o && (o.status === 'enviado' || o.status === 'recusado')}<button class="btn" onclick={() => (confirmar = 'revisar')}>Nova revisão</button>{/if}
        {#if o?.status === 'rascunho'}<button class="btn btn-fantasma" onclick={() => (confirmar = 'descartar')}>Descartar</button>{/if}
        {#if editavel}<button class="btn btn-primario" disabled={form.salvando} onclick={form.enviar}>{form.salvando ? 'Salvando…' : 'Salvar'}</button>{/if}
      </div>
    </div>
    <!-- o projeto dele (1.2): o link, ou ligar a um projeto do cliente -->
    {#if o}<ProjetoDe tipo="orcamento" id={o.id} cliente={o.parceiro_nome} />{/if}

    {#if o?.status === 'substituido' && o.substituido_por}
      <div class="mb-3 rounded-[2px] border border-borda bg-superficie-2 px-3 py-2 text-[13px]">Há uma revisão mais nova. <a class="link" href={`#/orcamentos/${o.substituido_por}`}>Abrir</a></div>
    {/if}
    {#if o?.aceite}
      <div class="mb-3 rounded-[2px] border border-ok/25 bg-ok-suave px-3 py-2 text-[13px] text-ok">
        Aceito em {dataBr(o.aceite.em)} por {o.aceite.por} ({CANAIS[o.aceite.canal]}){o.dados.opcoes.length > 1 ? `, opção ${o.dados.opcoes[o.aceite.opcao]?.nome}` : ''}: <b>{moeda(o.aceite.valor)}</b>.
        {#if contrato}<a class="link ml-1" href={`#/contratos/${contrato.id}`}>Contrato {contrato.codigo}</a>{/if}
        {#if ordem}<a class="link ml-1" href={`#/os/${ordem.id}`}>{ordem.codigo}</a>{/if}
      </div>
    {/if}
    {#if o?.recusa}
      <div class="mb-3 rounded-[2px] border border-perigo/25 bg-perigo-suave px-3 py-2 text-[13px] text-perigo">Recusado em {dataBr(o.recusa.em)}: {MOTIVOS[o.recusa.motivo]}{o.recusa.obs ? ` — ${o.recusa.obs}` : ''}.</div>
    {/if}

    <div class="grid gap-4 lg:grid-cols-[1fr_280px]">
      <div class="space-y-4">
        <fieldset class="card" disabled={!editavel}>
          <div class="grade-form p-4">
            <Campo rotulo="Cliente" obrigatorio erro={form.de('parceiro_id', 'Escolha o cliente')}>
              <select class="input" value={d.parceiro_id ? String(d.parceiro_id) : ''} onchange={(e) => d && ((d.parceiro_id = Number(e.currentTarget.value)), (d.contato_id = null))}>
                <option value="">Escolha…</option>
                {#each clientes as c (c.id)}<option value={String(c.id)}>{c.nome_fantasia ?? c.nome}</option>{/each}
              </select>
            </Campo>
            <Campo rotulo="Aos cuidados de" erro={form.de('contato_id', 'Contato de outro cliente')}>
              <select class="input" value={d.contato_id ? String(d.contato_id) : ''} onchange={(e) => d && (d.contato_id = e.currentTarget.value ? Number(e.currentTarget.value) : null)}>
                <option value="">—</option>
                {#each contatos as c (c.id)}<option value={String(c.id)}>{c.nome}{c.cargo ? ` (${c.cargo})` : ''}</option>{/each}
              </select>
            </Campo>
            <Campo rotulo="Título" obrigatorio erro={form.de('titulo', 'Dê um título')} classe="inteiro"><input class="input" bind:value={d.titulo} placeholder="PMOC dos aparelhos do bloco B" /></Campo>
            <div class="inteiro grid grid-cols-2 gap-3 sm:grid-cols-4">
              <Campo rotulo="Data"><input class="input" type="date" value={d.data ?? ''} onchange={(e) => d && (d.data = e.currentTarget.value || null)} /></Campo>
              <Campo rotulo="Validade (dias)" erro={form.de('validade_dias', 'De 1 a 365')}><input class="input" type="number" min="1" max="365" bind:value={d.validade_dias} /></Campo>
              <Campo rotulo="Impostos (%)" dica="Sobre o preço"><input class="input num" inputmode="decimal" bind:value={d.impostos_percentual} /></Campo>
              <Campo rotulo="Margem (%)" erro={form.de('margem_percentual', 'Impostos + margem abaixo de 95%')} dica="Lucro desejado"><input class="input num" inputmode="decimal" bind:value={d.margem_percentual} /></Campo>
            </div>
          </div>
        </fieldset>

        <section class="card">
          <div class="flex items-end gap-2 px-3 pt-2">
            <Abas {abas} bind:atual={aba} />
            {#if editavel}<button type="button" class="btn btn-sm mb-1 ml-auto" onclick={novaOpcao}>+ Opção</button>{/if}
          </div>
          {#if d.opcoes[Number(aba)]}
            {#if d.opcoes.length > 1 && editavel}
              <div class="flex flex-wrap items-center gap-3 border-b border-borda px-4 py-2 text-[13px]">
                <input class="input w-56" bind:value={d.opcoes[Number(aba)].nome} aria-label="Nome da opção" />
                <label class="flex items-center gap-1"><input type="radio" name="recomendada" checked={d.opcoes[Number(aba)].recomendada} onchange={() => d?.opcoes.forEach((x, i) => (x.recomendada = i === Number(aba)))} /> recomendada</label>
                <button type="button" class="btn btn-fantasma btn-sm ml-auto" onclick={() => tirarOpcao(Number(aba))}>Tirar esta opção</button>
              </div>
            {/if}
            <ItensOpcao bind:opcao={d.opcoes[Number(aba)]} totais={totais[Number(aba)] ?? null} {editavel} {servicos} />
          {/if}
          {#if form.erro === 'opcoes'}<p class="px-4 pb-3 text-[12px] text-perigo">Confira as opções e os itens.</p>{/if}
        </section>

        <fieldset class="card" disabled={!editavel}>
          <div class="card-titulo">Textos da proposta</div>
          <div class="grade-form p-4">
            <!-- a apresentação sugerida parte do orçamento salvo: cliente, itens, preço, prazo e condições (0.8) -->
            {#if editavel}<div class="inteiro"><SugestaoTexto cmd="sugestao_apresentacao" id={o?.id ?? null} rotulo="Sugerir a apresentação" dica="A partir do que está salvo: salve antes os itens, o prazo e as condições" onusar={(t) => d && (d.apresentacao = t)} /></div>{/if}
            <Campo rotulo="Apresentação" classe="inteiro"><textarea class="input" rows="3" bind:value={d.apresentacao} placeholder="Agradecemos a oportunidade…"></textarea></Campo>
            <Campo rotulo="Condições de pagamento"><textarea class="input" rows="2" bind:value={d.condicoes_pagamento} placeholder="50% no aceite e 50% na entrega"></textarea></Campo>
            <Campo rotulo="Prazo de execução"><textarea class="input" rows="2" bind:value={d.prazo_execucao} placeholder="10 dias úteis após o aceite"></textarea></Campo>
            <Campo rotulo="Observações" classe="inteiro"><textarea class="input" rows="2" bind:value={d.observacoes}></textarea></Campo>
          </div>
        </fieldset>
      </div>

      <aside class="space-y-3 lg:sticky lg:top-4 lg:self-start">
        <ResumoOpcao t={totais[Number(aba)] ?? null} impostos={String(d.impostos_percentual)} />
        {#if totais.length > 1}
          <section class="card p-4 text-[13px]">
            <div class="rotulo mb-2">Opções</div>
            {#each d.opcoes as x, i (i)}<div class="flex justify-between"><span>{x.nome}{x.recomendada ? ' ★' : ''}</span><span class="num">{moeda(totais[i]?.preco)}</span></div>{/each}
          </section>
        {/if}
        {#if o && o.revisoes.length > 1}
          <section class="card p-4 text-[13px]">
            <div class="rotulo mb-2">Revisões</div>
            {#each o.revisoes as r (r.id)}<div><a class="link" href={`#/orcamentos/${r.id}`}>Rev.{r.revisao}</a> <span class="text-texto-3">{r.status}</span></div>{/each}
          </section>
        {/if}
      </aside>
    </div>
    <!-- os documentos dele: ART, laudos, projetos, o assinado (GED, 1.1) -->
    {#if o}<div class="mt-4"><DocumentosDe alvo="orcamento" id={o.id} nome={`${o.codigo} · ${o.dados.titulo}`} /></div>{/if}
  {/if}
</div>

{#if o}
  <Proposta bind:aberto={verProposta} id={o.id} />
  <EnvioModal bind:aberto={verEnvio} {envio} onproposta={() => (verProposta = true)} />
  <RespostaModal bind:aberto={() => resposta !== null, (v) => { if (!v) resposta = null; }} tipo={resposta ?? 'aceite'} {o} onfeito={aplicar} />
{/if}
<Confirmar bind:aberto={() => confirmar === 'descartar', (v) => { if (!v) confirmar = null; }} titulo="Descartar o rascunho?" texto="Ele sai da lista de orçamentos (nada é apagado)." rotulo="Descartar" perigo onconfirmar={descartar} />
<Confirmar bind:aberto={() => confirmar === 'revisar', (v) => { if (!v) confirmar = null; }} titulo="Abrir uma nova revisão?" texto="A revisão nova nasce como rascunho com tudo desta; esta fica como substituída." rotulo="Abrir revisão" onconfirmar={revisar} />
