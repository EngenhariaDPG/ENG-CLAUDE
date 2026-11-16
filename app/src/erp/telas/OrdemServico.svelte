<script lang="ts">
  // Uma ordem de serviço. Nova (`id` vazio): em branco, ou montada do contrato (`contrato`) ou do
  // orçamento aceito (`orcamento`). Na execução: agenda, checklist, horas e materiais, fotos, o que
  // foi feito e as não conformidades; "Concluir" pede o checklist obrigatório e o relato. O
  // relatório sai para imprimir ou salvar em PDF. As regras ficam em `eng-erp-os`.
  import { onMount, untrack } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { Contato, CustoHora, DadosOs, OsCompleta, ResumoParceiro, ResumoServico } from '../gerado/api';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, moeda, numero } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import DocumentoModal from '../ui/DocumentoModal.svelte';
  import Apontamentos from './os/Apontamentos.svelte';
  import Checklist from './os/Checklist.svelte';
  import Constatacoes from './os/Constatacoes.svelte';
  import FimModal from './os/FimModal.svelte';
  import Fotos from './os/Fotos.svelte';
  import { ORIGENS, STATUS } from './os/comum';
  import ProjetoDe from '../ui/ProjetoDe.svelte';
  import DocumentosDe from '../ui/DocumentosDe.svelte';

  // `projeto` (1.2): a OS nova nasce do projeto — o cliente vem dele e, ao salvar, fica ligada
  let { id, contrato, orcamento, projeto }: { id?: number; contrato?: number; orcamento?: number; projeto?: number } = $props();

  let os = $state<OsCompleta | null>(null);
  let d = $state<DadosOs | null>(null);
  let clientes = $state<ResumoParceiro[]>([]);
  let contatos = $state<Contato[]>([]);
  let servicos = $state<ResumoServico[]>([]);
  let custos = $state<CustoHora[]>([]);
  let relatorio = $state(false);
  let fim = $state<'concluir' | 'cancelar' | null>(null);

  const editavel = $derived(!os || os.status === 'aberta' || os.status === 'em_execucao');

  onMount(async () => {
    try {
      [clientes, servicos, custos] = await Promise.all([
        chamar('parceiro_listar', { papel: 'cliente' }),
        chamar('servico_listar'),
        chamar('custo_hora_listar'),
      ]);
      if (id) aplicar(await chamar('os_ver', { id }));
      else if (contrato) d = await chamar('os_do_contrato', { contrato_id: contrato });
      else if (orcamento) d = await chamar('os_do_orcamento', { orcamento_id: orcamento });
      else {
        d = await chamar('os_nova');
        if (projeto) d.parceiro_id = (await chamar('projeto_ver', { id: projeto })).resumo.dados.parceiro_id;
      }
    } catch (e) {
      tratarErro(e);
    }
  });
  function aplicar(r: OsCompleta) {
    os = r;
    d = $state.snapshot(r.dados);
  }
  /** Uma foto anexada: guarda a lista nova sem perder o que está sendo editado. */
  function fotoAnexada(r: OsCompleta) {
    if (os) os = r;
    if (d) d.fotos = $state.snapshot(r.dados.fotos);
  }

  // os contatos do cliente escolhido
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

  const form = new Formulario(async () => {
    if (!d) return;
    const r = await chamar('os_salvar', { id: os?.id ?? null, dados: d });
    toast.ok(os ? 'OS salva' : `${r.codigo} criada`);
    if (!os && projeto) await chamar('projeto_ligar', { id: projeto, tipo: 'os', alvo_id: r.id }).catch(tratarErro);
    if (!os) ir(`/os/${r.id}`);
    else aplicar(r);
  });

  /** Salva (se mudou algo) antes de iniciar ou concluir. */
  async function salvarAntes(): Promise<boolean> {
    if (!editavel) return true;
    await form.enviar();
    return !form.erro;
  }
  async function iniciar() {
    if (!(await salvarAntes())) return;
    const r = await executar('os_iniciar', { id: os!.id }, 'Execução iniciada');
    if (r) aplicar(r);
  }
  async function concluir() {
    if (await salvarAntes()) fim = 'concluir';
  }
  async function reabrir() {
    const r = await executar('os_reabrir', { id: os!.id }, 'OS reaberta');
    if (r) aplicar(r);
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-3"><a class="link text-[13px]" href="#/os">← Ordens de serviço</a></div>
  {#if !d}
    <Carregando />
  {:else}
    <div class="mb-4 flex flex-wrap items-center gap-2">
      <h1 class="text-lg font-semibold">{os ? `${os.codigo} · ${os.dados.titulo}` : 'Nova ordem de serviço'}</h1>
      {#if os}<Badge texto={STATUS[os.status][0]} tom={STATUS[os.status][1]} />{/if}
      {#if os?.atrasada}<Badge texto="atrasada" tom="amarelo" />{/if}
      <div class="ml-auto flex flex-wrap gap-2">
        {#if os}<button class="btn" onclick={() => (relatorio = true)}>Relatório</button>{/if}
        {#if os?.status === 'aberta'}<button class="btn" onclick={iniciar}>Iniciar</button>{/if}
        {#if os && editavel}
          <button class="btn btn-fantasma" onclick={() => (fim = 'cancelar')}>Cancelar OS</button>
          <button class="btn btn-ok" onclick={concluir}>Concluir</button>
        {/if}
        {#if os?.status === 'concluida'}<button class="btn" onclick={reabrir}>Reabrir</button>{/if}
        {#if editavel}<button class="btn btn-primario" disabled={form.salvando} onclick={form.enviar}>{form.salvando ? 'Salvando…' : 'Salvar'}</button>{/if}
      </div>
    </div>
    <!-- o projeto dele (1.2): o link, ou ligar a um projeto do cliente -->
    {#if os}<ProjetoDe tipo="os" id={os.id} cliente={os.parceiro_nome} />{/if}

    {#if os?.conclusao}
      <div class="mb-3 rounded-[2px] border border-ok/25 bg-ok-suave px-3 py-2 text-[13px] text-ok">
        Concluída em {dataBr(os.conclusao.executada_em)}{os.conclusao.recebido_por ? `; recebida por ${os.conclusao.recebido_por}` : ''}.
        {#if os.dados.valor_a_faturar && Number(os.dados.valor_a_faturar) > 0}<span class="text-texto-2">A faturar: <b>{moeda(os.dados.valor_a_faturar)}</b> (o Financeiro cobra na 0.6).</span>{/if}
      </div>
    {/if}
    {#if os?.cancelamento}
      <div class="mb-3 rounded-[2px] border border-borda bg-superficie-2 px-3 py-2 text-[13px]">Cancelada em {dataBr(os.cancelamento.em)}: {os.cancelamento.motivo}.</div>
    {/if}

    <div class="grid gap-4 lg:grid-cols-[1fr_280px]">
      <div class="space-y-4">
        <fieldset class="card" disabled={!editavel}>
          <div class="grade-form p-4">
            <Campo rotulo="Cliente" obrigatorio erro={form.de('parceiro_id', 'Escolha o cliente')}>
              <select class="input" disabled={!!d.contrato_id || !!os} value={d.parceiro_id ? String(d.parceiro_id) : ''} onchange={(e) => d && ((d.parceiro_id = Number(e.currentTarget.value)), (d.contato_id = null))}>
                <option value="">Escolha…</option>
                {#each clientes as x (x.id)}<option value={String(x.id)}>{x.nome_fantasia ?? x.nome}</option>{/each}
              </select>
            </Campo>
            <Campo rotulo="Contato no local" erro={form.de('contato_id', 'Contato de outro cliente')}>
              <select class="input" value={d.contato_id ? String(d.contato_id) : ''} onchange={(e) => d && (d.contato_id = e.currentTarget.value ? Number(e.currentTarget.value) : null)}>
                <option value="">—</option>
                {#each contatos as x (x.id)}<option value={String(x.id)}>{x.nome}{x.cargo ? ` (${x.cargo})` : ''}</option>{/each}
              </select>
            </Campo>
            <Campo rotulo="Título" obrigatorio erro={form.de('titulo', 'Dê um título')} classe="inteiro"><input class="input" bind:value={d.titulo} placeholder="Vazamento na casa de máquinas" /></Campo>
            <div class="inteiro grid grid-cols-2 gap-3 sm:grid-cols-4">
              <Campo rotulo="Data"><input class="input" type="date" value={d.data_prevista ?? ''} onchange={(e) => d && (d.data_prevista = e.currentTarget.value || null)} /></Campo>
              <Campo rotulo="Hora" erro={form.de('hora_prevista', 'Formato 08:30')}><input class="input" type="time" value={d.hora_prevista ?? ''} onchange={(e) => d && (d.hora_prevista = e.currentTarget.value || null)} /></Campo>
              <Campo rotulo="Quem vai"><input class="input" value={d.responsavel ?? ''} oninput={(e) => d && (d.responsavel = e.currentTarget.value || null)} /></Campo>
              <Campo rotulo="A faturar" dica={d.contrato_id ? 'Do contrato: pelas parcelas' : 'Ao concluir'} erro={form.de('valor_a_faturar', 'Valor inválido')}>
                <input class="input num" inputmode="decimal" disabled={!!d.contrato_id} value={d.valor_a_faturar ?? ''} oninput={(e) => d && (d.valor_a_faturar = e.currentTarget.value || null)} />
              </Campo>
            </div>
            <Campo rotulo="Local" dica="Vazio = o endereço do cliente" classe="inteiro"><input class="input" value={d.local ?? ''} oninput={(e) => d && (d.local = e.currentTarget.value || null)} /></Campo>
            <Campo rotulo="O que foi pedido" classe="inteiro"><textarea class="input" rows="2" value={d.descricao ?? ''} oninput={(e) => d && (d.descricao = e.currentTarget.value || null)}></textarea></Campo>
          </div>
        </fieldset>

        <section class="card">
          <div class="card-titulo">Checklist</div>
          <Checklist bind:itens={d.checklist} {editavel} {servicos} />
        </section>

        <section class="card">
          <div class="card-titulo">O que foi feito</div>
          <Constatacoes bind:relato={d.relato} bind:naoConformidades={d.nao_conformidades} {editavel} osId={os?.id ?? null} />
        </section>

        <section class="card">
          <div class="card-titulo">Fotos</div>
          <Fotos bind:fotos={d.fotos} id={os?.id ?? null} {editavel} onanexada={fotoAnexada} />
        </section>

        <section class="card">
          <div class="card-titulo">Horas e materiais</div>
          <Apontamentos bind:horas={d.horas} bind:materiais={d.materiais} {custos} {editavel} />
          {#if form.erro === 'horas' || form.erro === 'materiais'}<p class="px-4 pb-3 text-[12px] text-perigo">Confira as horas e os materiais.</p>{/if}
        </section>

        <fieldset class="card" disabled={!editavel}>
          <div class="p-4"><Campo rotulo="Observações (só para você)"><textarea class="input" rows="2" value={d.observacoes ?? ''} oninput={(e) => d && (d.observacoes = e.currentTarget.value || null)}></textarea></Campo></div>
        </fieldset>
      </div>

      <aside class="space-y-3 text-[13px] lg:sticky lg:top-4 lg:self-start">
        <section class="card space-y-1 p-4">
          <div class="rotulo mb-1">Resumo</div>
          {#if os}<div class="flex justify-between"><span class="text-texto-2">Origem</span><span>{ORIGENS[os.origem]}</span></div>{/if}
          {#if d.contrato_id}<div class="flex justify-between"><span class="text-texto-2">Contrato</span><a class="link" href={`#/contratos/${d.contrato_id}`}>{os?.contrato_codigo ?? 'abrir'}</a></div>{/if}
          {#if d.orcamento_id}<div class="flex justify-between"><span class="text-texto-2">Orçamento</span><a class="link" href={`#/orcamentos/${d.orcamento_id}`}>{os?.orcamento_codigo ?? 'abrir'}</a></div>{/if}
          <div class="flex justify-between"><span class="text-texto-2">Checklist</span><span>{d.checklist.filter((i) => i.situacao !== 'pendente').length}/{d.checklist.length}</span></div>
          <div class="flex justify-between"><span class="text-texto-2">Fotos</span><span>{d.fotos.length}</span></div>
          {#if os}<div class="flex justify-between"><span class="text-texto-2">Horas</span><span class="num">{numero(os.horas)}</span></div>{/if}
        </section>
        {#if os && editavel && os.pendencias.length}
          <section class="card p-4">
            <div class="rotulo mb-1">Para concluir, falta</div>
            <ul class="list-disc space-y-0.5 pl-4 text-texto-2">{#each os.pendencias as p (p)}<li>{p}</li>{/each}</ul>
          </section>
        {/if}
        {#if os && Number(os.custo) > 0}
          <section class="card p-4">
            <div class="rotulo mb-1">Só para você</div>
            <div class="flex justify-between"><span class="text-texto-2">Custo realizado</span><span class="num">{moeda(os.custo)}</span></div>
            <p class="mt-1 text-[11px] text-texto-3">Horas × custo da hora do dia + materiais. Não sai no relatório.</p>
          </section>
        {/if}
      </aside>
    </div>
    <!-- os documentos dele: ART, laudos, projetos, o assinado (GED, 1.1) -->
    {#if os}<div class="mt-4"><DocumentosDe alvo="os" id={os.id} nome={`${os.codigo} · ${os.dados.titulo}`} /></div>{/if}
  {/if}
</div>

{#if os}
  <DocumentoModal bind:aberto={relatorio} titulo="Relatório" carregar={() => chamar('os_relatorio', { id: os!.id })} />
  <FimModal bind:aberto={() => fim !== null, (v) => { if (!v) fim = null; }} tipo={fim ?? 'concluir'} {os} onfeito={aplicar} />
{/if}
