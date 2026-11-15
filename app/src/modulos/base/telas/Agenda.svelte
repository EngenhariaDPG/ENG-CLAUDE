<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { data, TIPOS_TAREFA } from '$lib/formato';
  import type { AgendaHoje, Tarefa } from '$lib/tipos';
  import Abas from '$lib/ui/Abas.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import ListaTarefas from '../ListaTarefas.svelte';
  import FormTarefa from '../FormTarefa.svelte';

  let a = $state<AgendaHoje | null>(null);
  let aba = $state('hoje');
  let feitas = $state<Tarefa[]>([]);
  let tipo = $state('');
  let nova = $state(false);
  let feriadosAberto = $state(false);
  let feriados = $state<{ nacionais: { data: string; nome: string }[]; locais: { data: string; nome: string }[] } | null>(null);
  let fData = $state('');
  let fNome = $state('');

  async function carregar() {
    try {
      a = await chamar('agenda_hoje');
      if (aba === 'feitas') await carregarFeitas();
    } catch (e) {
      tratarErro(e);
    }
  }
  async function carregarFeitas() {
    const [c, d] = await Promise.all([
      chamar('tarefa_listar', { filtro: { estado: 'concluida', limite: 60, tipo: tipo || null } }),
      chamar('tarefa_listar', { filtro: { estado: 'descartada', limite: 20, tipo: tipo || null } }),
    ]);
    feitas = [...c, ...d].sort((x, y) => (y.concluida_em ?? '').localeCompare(x.concluida_em ?? ''));
  }
  onMount(carregar);
  $effect(() => aoNovo(() => (nova = true)));
  $effect(() => {
    if (aba === 'feitas') carregarFeitas().catch(tratarErro);
  });

  const filtrar = (l: Tarefa[]) => (tipo ? l.filter((t) => t.tipo === tipo) : l);

  async function abrirFeriados() {
    feriadosAberto = true;
    feriados = await chamar('feriado_listar', {});
  }
  async function salvarFeriado() {
    if (await executar('feriado_salvar', { data: fData, nome: fNome }, 'Feriado salvo')) {
      fData = '';
      fNome = '';
      feriados = await chamar('feriado_listar', {});
      carregar();
    }
  }
  async function removerFeriado(d: string) {
    if (await executar('feriado_remover', { data: d })) feriados = await chamar('feriado_listar', {});
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4 flex flex-wrap items-end justify-between gap-3">
    <div>
      <h1 class="titulo-pagina">Agenda</h1>
      <p class="sub">O que o Eng não faz sozinho vira tarefa com data. Nada cai no chão.</p>
    </div>
    <div class="flex gap-2">
      <button class="btn" onclick={abrirFeriados}>Feriados</button>
      <button class="btn btn-primario" onclick={() => (nova = true)}>Nova tarefa</button>
    </div>
  </div>

  {#if !a}
    <Carregando />
  {:else}
    <div class="mb-4 rounded-[2px] border border-borda bg-superficie px-4 py-3 text-[13px]">
      {#each a.resumo as r, i (i)}<p class={i === 0 ? 'font-medium' : 'text-texto-2'}>{r}</p>{/each}
      {#if a.concluidas_hoje > 0}<p class="text-ok">{a.concluidas_hoje} concluída(s) hoje.</p>{/if}
    </div>

    <div class="mb-3 flex flex-wrap items-center justify-between gap-2">
      <Abas
        abas={[
          { id: 'hoje', rotulo: 'Hoje', contagem: a.atrasadas.length + a.de_hoje.length },
          { id: 'proximas', rotulo: 'Próximos 7 dias', contagem: a.proximas.length },
          { id: 'feitas', rotulo: 'Feitas' },
        ]}
        bind:atual={aba}
      />
      <select class="input w-56" bind:value={tipo} onchange={() => aba === 'feitas' && carregarFeitas()}>
        <option value="">Todos os tipos</option>
        {#each Object.entries(TIPOS_TAREFA) as [k, v] (k)}<option value={k}>{v}</option>{/each}
      </select>
    </div>

    {#if aba === 'hoje'}
      {#if a.atrasadas.length}
        <section class="card mb-4">
          <div class="card-titulo text-perigo">Atrasadas <span class="font-normal">{filtrar(a.atrasadas).length}</span></div>
          <ListaTarefas tarefas={filtrar(a.atrasadas)} onmudou={carregar} />
        </section>
      {/if}
      <section class="card">
        <div class="card-titulo">Hoje · {data(a.hoje)}</div>
        <ListaTarefas tarefas={filtrar(a.de_hoje)} onmudou={carregar} vazio="Nada para hoje. Bom trabalho." />
      </section>
    {:else if aba === 'proximas'}
      <section class="card">
        <ListaTarefas tarefas={filtrar(a.proximas)} onmudou={carregar} vazio="Nada marcado para os próximos dias." />
      </section>
    {:else}
      <section class="card">
        <ListaTarefas tarefas={feitas} onmudou={carregar} vazio="Nenhuma tarefa concluída ainda." />
      </section>
    {/if}
  {/if}
</div>

<FormTarefa bind:aberto={nova} onsalvo={carregar} />

<Modal bind:aberto={feriadosAberto} titulo="Feriados" largura="max-w-lg">
  <p class="mb-3 text-[12px] text-texto-2">Tarefas automáticas nunca caem em fim de semana ou feriado. Os nacionais o Eng já sabe; cadastre os da sua cidade.</p>
  {#if feriados}
    <div class="mb-3 flex items-end gap-2">
      <Campo rotulo="Data"><input class="input" type="date" bind:value={fData} /></Campo>
      <Campo rotulo="Nome" classe="flex-1"><input class="input" bind:value={fNome} placeholder="Aniversário da cidade" /></Campo>
      <button class="btn btn-primario" disabled={!fData || !fNome} onclick={salvarFeriado}>Adicionar</button>
    </div>
    <div class="grid gap-4 sm:grid-cols-2 text-[12px]">
      <div>
        <div class="rotulo">Locais</div>
        {#each feriados.locais as f (f.data)}
          <div class="flex items-center justify-between py-0.5">{data(f.data)} · {f.nome}<button class="btn btn-fantasma btn-sm" aria-label="Remover" onclick={() => removerFeriado(f.data)}>✕</button></div>
        {:else}<p class="text-texto-3">Nenhum.</p>{/each}
      </div>
      <div>
        <div class="rotulo">Nacionais</div>
        {#each feriados.nacionais as f (f.data + f.nome)}<div class="py-0.5 text-texto-2">{data(f.data)} · {f.nome}</div>{/each}
      </div>
    </div>
  {:else}<Carregando />{/if}
</Modal>
