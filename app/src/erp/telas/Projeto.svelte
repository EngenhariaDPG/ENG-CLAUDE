<script lang="ts">
  // Um projeto (1.2): tudo do trabalho de um cliente num lugar só. Em cima, o código, o título, o
  // cliente, a situação e os botões de mudar a situação. Abas: Resumo (os números, a ficha, as
  // próximas etapas), Cronograma (tabela + Gantt), Orçamentos/contratos/OS, Documentos e Financeiro.
  import { chamar, executar, tratarErro } from '../api';
  import type { DadosProjeto, ProjetoCompleto, StatusProjeto } from '../gerado/api';
  import { paraErro } from '$lib/canal';
  import { data as dataBr, hojeISO } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import DocumentosDe from '../ui/DocumentosDe.svelte';
  import Cronograma from './projetos/Cronograma.svelte';
  import Ficha from './projetos/Ficha.svelte';
  import Financeiro from './projetos/Financeiro.svelte';
  import Itens from './projetos/Itens.svelte';
  import { rotuloAcao, STATUS } from './projetos/comum';
  import { alternarFixado, esquecerProjeto, fixado, lembrarProjeto } from '../recentes';

  let { id }: { id?: number } = $props();
  let p = $state<ProjetoCompleto | null>(null);
  let dados = $state<DadosProjeto | null>(null);
  let erros = $state<Record<string, string>>({});
  let aba = $state('resumo');
  let mudar = $state<StatusProjeto | null>(null);
  let motivo = $state('');
  let entregue = $state(hojeISO());
  let arquivar = $state(false);

  /** Fixado (estrela): aparece em "Fixados" na tela Hoje (1.4). */
  let estrela = $state(false);
  function mostrar(r: ProjetoCompleto) {
    p = r;
    dados = structuredClone($state.snapshot(r.resumo.dados));
    // 1.4: lembra para os "Recentes" e para a tela inicial "último projeto aberto"; o arquivado sai
    const lembrado = { id: r.resumo.id, codigo: r.resumo.codigo, titulo: r.resumo.dados.titulo, cliente: r.resumo.parceiro_nome };
    if (r.resumo.arquivado) esquecerProjeto(r.resumo.id);
    else lembrarProjeto(lembrado);
    estrela = fixado(r.resumo.id);
  }
  function trocarEstrela() {
    if (!p) return;
    const r = p.resumo;
    estrela = alternarFixado({ id: r.id, codigo: r.codigo, titulo: r.dados.titulo, cliente: r.parceiro_nome });
    toast.ok(estrela ? 'Projeto fixado no Hoje' : 'Projeto solto do Hoje');
  }
  $effect(() => {
    if (id) chamar('projeto_ver', { id }).then(mostrar, tratarErro);
  });
  const mudou = $derived(!!p && !!dados && JSON.stringify(dados) !== JSON.stringify(p.resumo.dados));
  const fechado = $derived(!p || p.resumo.arquivado || p.resumo.status === 'cancelado');

  async function gravar() {
    if (!p || !dados) return;
    erros = {};
    try {
      mostrar(await chamar('projeto_salvar', { id: p.resumo.id, dados }));
      toast.ok('Ficha gravada');
    } catch (e) {
      const err = paraErro(e);
      if (err.campo) erros = { [err.campo]: err.message };
      toast.erro(err.message);
    }
  }
  async function confirmarSituacao() {
    if (!p || !mudar) return;
    const r = await executar('projeto_situacao', { id: p.resumo.id, status: mudar, motivo: motivo || null, entregue_em: mudar === 'concluido' ? entregue : null }, `Projeto ${STATUS[mudar][0]}`);
    if (r) {
      mostrar(r);
      mudar = null;
      motivo = '';
    }
  }
  async function trocarArquivado(arq: boolean) {
    if (!p) return;
    const r = await executar('projeto_arquivar', { id: p.resumo.id, arquivar: arq }, arq ? 'Projeto arquivado' : 'Projeto de volta');
    if (r) mostrar(r);
  }
  // as etapas que pedem atenção: atrasadas e as que terminam nos próximos 7 dias
  const proximas = $derived.by(() => {
    if (!p) return [];
    const limite = new Date(Date.now() + 7 * 86_400_000).toISOString().slice(0, 10);
    const g = p.calculo.etapas;
    return p.cronograma
      .map((e, i) => ({ e, c: g[i] }))
      .filter(({ e, c }) => c && !c.grupo && !e.concluida_em && c.fim <= limite)
      .slice(0, 8);
  });
  const abas = $derived([
    { id: 'resumo', rotulo: 'Resumo' },
    { id: 'cronograma', rotulo: `Cronograma${p?.cronograma.length ? ` (${p.cronograma.length})` : ''}` },
    { id: 'itens', rotulo: `Orçamentos, contratos e OS${p?.itens.length ? ` (${p.itens.length})` : ''}` },
    { id: 'documentos', rotulo: 'Documentos' },
    { id: 'financeiro', rotulo: 'Financeiro' },
  ]);
</script>

<div class="w-full space-y-4 px-6 py-5">
  {#if !p || !dados}
    <Carregando />
  {:else}
    {@const r = p.resumo}
    <div class="flex flex-wrap items-center gap-2">
      <a class="text-[12px] text-texto-3 hover:underline" href="#/projetos">Projetos</a>
      <span class="text-texto-3">/</span>
      <a class="text-[12px] text-texto-3 hover:underline" href="#/clientes/{r.dados.parceiro_id}">{r.parceiro_nome}</a>
      <span class="text-texto-3">/</span>
      <h1 class="text-lg font-semibold">{r.dados.titulo}</h1>
      <span class="font-mono text-[12px] text-texto-3">{r.codigo}</span>
      <Badge texto={STATUS[r.status][0]} tom={STATUS[r.status][1]} />
      {#if r.atrasado}<Badge texto="atrasado" tom="vermelho" />{/if}
      {#if r.arquivado}<Badge texto="arquivado" tom="cinza" />{/if}
      {#if !r.arquivado}
        <button class="btn btn-fantasma btn-sm {estrela ? 'text-alerta' : 'text-texto-3'}" onclick={trocarEstrela}
          aria-pressed={estrela} title={estrela ? 'Soltar do Hoje' : 'Fixar no Hoje'} aria-label={estrela ? 'Soltar do Hoje' : 'Fixar no Hoje'}>{estrela ? '★' : '☆'}</button>
      {/if}
      <div class="ml-auto flex flex-wrap gap-2">
        {#if !r.arquivado}
          {#each p.proximas as s (s)}
            <button class="btn {s === 'em_andamento' || s === 'concluido' ? 'btn-primario' : s === 'cancelado' ? 'btn-fantasma' : ''}" onclick={() => { mudar = s; motivo = ''; }}>{rotuloAcao(r.status, s)}</button>
          {/each}
          <button class="btn btn-fantasma" onclick={() => (arquivar = true)}>Arquivar</button>
        {:else}
          <button class="btn" onclick={() => trocarArquivado(false)}>Desarquivar</button>
        {/if}
      </div>
    </div>
    {#if p.motivo && (r.status === 'pausado' || r.status === 'cancelado')}
      <p class="rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-[12px] text-alerta">{STATUS[r.status][0]} em {dataBr(String(p.motivo.em ?? ''))}: {p.motivo.motivo}</p>
    {/if}

    <Abas abas={abas} bind:atual={aba} />

    {#if aba === 'resumo'}
      <div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
        <div class="card px-4 py-3">
          <div class="text-[11px] text-texto-3 uppercase">Feito</div>
          <div class="num text-[22px] font-semibold">{r.percentual}%</div>
          <div class="mt-1 h-1.5 rounded-full bg-superficie-2"><div class="h-1.5 rounded-full bg-acento" style="width: {r.percentual}%"></div></div>
        </div>
        <div class="card px-4 py-3">
          <div class="text-[11px] text-texto-3 uppercase">Fim pelo cronograma</div>
          <div class="num text-[22px] font-semibold {r.atrasado ? 'text-perigo' : ''}">{r.fim ? dataBr(r.fim) : '—'}</div>
          <div class="text-[11px] text-texto-3">{r.entregue_em ? `entregue em ${dataBr(r.entregue_em)}` : r.dados.entrega_prevista ? `entrega combinada ${dataBr(r.dados.entrega_prevista)}` : 'sem entrega combinada'}</div>
        </div>
        <div class="card px-4 py-3">
          <div class="text-[11px] text-texto-3 uppercase">Etapas atrasadas</div>
          <div class="num text-[22px] font-semibold {r.etapas_atrasadas ? 'text-perigo' : ''}">{r.etapas_atrasadas}</div>
          <div class="text-[11px] text-texto-3">de {r.etapas} no cronograma</div>
        </div>
        <div class="card px-4 py-3">
          <div class="text-[11px] text-texto-3 uppercase">Linha de base</div>
          <div class="num text-[22px] font-semibold {p.calculo.desvio && p.calculo.desvio > 0 ? 'text-perigo' : ''}">{p.calculo.desvio === null ? '—' : p.calculo.desvio > 0 ? `+${p.calculo.desvio} d` : p.calculo.desvio < 0 ? `${p.calculo.desvio} d` : 'no prazo'}</div>
          <div class="text-[11px] text-texto-3">{p.calculo.desvio === null ? 'guarde no Cronograma' : 'fim de agora × planejado'}</div>
        </div>
      </div>
      <div class="grid gap-4 lg:grid-cols-[minmax(0,1.3fr)_minmax(0,1fr)]">
        <section class="card">
          <div class="card-titulo">Ficha</div>
          <div class="p-4">
            <Ficha bind:dados {erros} />
            <div class="mt-3 flex justify-end"><button class="btn btn-primario" disabled={!mudou || fechado} onclick={gravar}>Gravar a ficha</button></div>
          </div>
        </section>
        <section class="card">
          <div class="card-titulo">Próximas etapas <button class="btn btn-sm ml-auto font-normal" onclick={() => (aba = 'cronograma')}>Abrir o cronograma</button></div>
          <div class="divide-y divide-borda text-[13px]">
            {#each proximas as { e, c } (e.id)}
              <div class="flex items-center gap-2 px-4 py-2">
                <span class="font-medium">{e.nome}</span>
                {#if e.responsavel}<span class="text-[12px] text-texto-3">{e.responsavel}</span>{/if}
                <span class="ml-auto text-[12px] {c.atrasada ? 'text-perigo' : 'text-texto-2'}">{c.atrasada ? 'atrasada desde' : 'até'} {dataBr(c.fim)}</span>
              </div>
            {:else}
              <p class="px-4 py-4 text-[13px] text-texto-3">{p.cronograma.length ? 'Nada atrasado nem terminando nesta semana.' : 'Monte o cronograma na aba Cronograma.'}</p>
            {/each}
          </div>
        </section>
      </div>
    {:else if aba === 'cronograma'}
      <Cronograma projeto={p} onmudou={mostrar} />
    {:else if aba === 'itens'}
      <Itens projeto={p} onmudou={mostrar} />
    {:else if aba === 'documentos'}
      <DocumentosDe alvo="projeto" id={r.id} nome={`${r.codigo} · ${r.dados.titulo}`} />
    {:else}
      <Financeiro projeto={p} />
    {/if}
  {/if}
</div>

<Modal bind:aberto={() => mudar !== null, (v) => { if (!v) mudar = null; }} titulo={mudar && p ? `${rotuloAcao(p.resumo.status, mudar)} o projeto` : ''} onenviar={confirmarSituacao}>
  {#if mudar === 'concluido'}
    <Campo rotulo="Entregue em"><input class="input" type="date" bind:value={entregue} /></Campo>
  {:else if mudar === 'pausado' || mudar === 'cancelado'}
    <Campo rotulo="Motivo" obrigatorio><textarea class="input" rows="3" bind:value={motivo} placeholder={mudar === 'pausado' ? 'Ex.: cliente sem acesso à caldeira até dia 10' : ''}></textarea></Campo>
  {:else}
    <p class="text-[13px]">O projeto fica {mudar ? STATUS[mudar][0] : ''}.</p>
  {/if}
  {#snippet rodape()}
    <button class="btn" onclick={() => (mudar = null)}>Voltar</button>
    <button class="btn btn-primario" onclick={confirmarSituacao}>Confirmar</button>
  {/snippet}
</Modal>
<Confirmar bind:aberto={arquivar} titulo="Arquivar o projeto?" texto="Ele sai das listas e do Hoje. Nada é apagado: os orçamentos, contratos, OS e documentos continuam onde estão, e dá para desarquivar." rotulo="Arquivar" onconfirmar={() => trocarArquivado(true)} />
