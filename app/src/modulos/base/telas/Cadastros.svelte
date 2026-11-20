<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import type { Setor, TamanhoSetor } from '$lib/tipos';
  import { formatarCnae } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import FormSetor from '../FormSetor.svelte';

  // ---- setores
  let setores = $state<Setor[] | null>(null);
  let arquivados = $state(false);
  let formSetor = $state(false);
  let editando = $state<Setor | null>(null);
  let tamanhos = $state<Record<number, TamanhoSetor>>({});

  async function carregarSetores() {
    try {
      setores = await chamar('setor_listar', { arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  async function contar(s: Setor) {
    const r = await executar('setor_tamanho', { id: s.id });
    if (r) tamanhos = { ...tamanhos, [s.id]: r };
  }
  async function arquivar(s: Setor) {
    if (await executar('setor_arquivar', { id: s.id, arquivar: !s.arquivado_em }, s.arquivado_em ? 'Setor reativado' : 'Setor arquivado')) carregarSetores();
  }

  onMount(carregarSetores);
</script>

<div class="w-full px-6 py-5">
  <!-- 2.42: aba "Setores" das Campanhas (antes era o item "Cadastros" do menu) -->
  <h1 class="titulo-pagina">Setores</h1>
  <p class="sub mb-4">Os setores de atuação (CNAEs) que as campanhas e o mercado usam: escolha sempre daqui, sem texto solto. Serviços ficam em Configurações → <a class="link" href="#/config/servicos">Catálogo de serviços</a>.</p>

    <div class="mb-3 flex flex-wrap items-center gap-3">
      <p class="text-[13px] text-texto-2">Setor = atividades oficiais (CNAE) + palavras no nome. Campanhas, segmentos e empresas usam setores cadastrados.</p>
      <label class="ml-auto flex items-center gap-1.5 text-[12px]"><input type="checkbox" bind:checked={arquivados} onchange={carregarSetores} /> mostrar arquivados</label>
      <button class="btn btn-primario" onclick={() => { editando = null; formSetor = true; }}>Novo setor</button>
    </div>
    {#if !setores}
      <Carregando />
    {:else if !setores.length}
      <Vazio titulo="Nenhum setor cadastrado" texto="Cadastre os setores que você atende (ex.: Construtoras, Indústrias metalúrgicas, Supermercados) para usar nas campanhas." />
    {:else}
      <div class="grid gap-3 md:grid-cols-2">
        {#each setores as s (s.id)}
          <section class="card p-4 {s.arquivado_em ? 'opacity-60' : ''}">
            <div class="flex items-start gap-2">
              <h2 class="text-[15px] font-semibold">{s.nome}</h2>
              {#if s.origem === 'ia'}<Badge texto="IA" tom="cinza" />{/if}
              {#if s.arquivado_em}<Badge texto="arquivado" />{/if}
              <span class="ml-auto text-[11px] text-texto-3">{s.em_uso ? `em ${s.em_uso} campanha(s)/segmento(s)` : 'sem uso'}</span>
            </div>
            <ul class="mt-2 space-y-0.5 text-[12px]">
              {#each s.cnaes as c (c.codigo)}<li><span class="font-mono text-texto-3">{formatarCnae(c.codigo)}</span> {c.descricao}</li>{/each}
            </ul>
            {#if s.palavras}<p class="mt-1 text-[12px] text-texto-2">Palavras no nome: {s.palavras}</p>{/if}
            {#if s.incluir_secundarios}<p class="text-[11px] text-texto-3">Inclui atividade secundária</p>{/if}
            {#if s.observacao}<p class="mt-1 text-[12px] text-texto-3">{s.observacao}</p>{/if}
            {#if tamanhos[s.id]}
              {@const t = tamanhos[s.id]}
              <div class="mt-2 rounded-[2px] bg-superficie-2 px-3 py-2 text-[12px]">
                {#if t.aviso}{t.aviso}{:else}
                  <b>{t.total}</b> empresas ativas na base local: {t.ufs.map((u) => `${u.uf} ${u.empresas}`).join(' · ')}
                  {#if t.cnaes_sem_empresas?.length}<div class="text-alerta">Sem nenhuma empresa na base: {t.cnaes_sem_empresas.map((c) => formatarCnae(c.codigo)).join(', ')}</div>{/if}
                {/if}
              </div>
            {/if}
            <div class="mt-3 flex gap-2">
              <button class="btn btn-sm" onclick={() => { editando = s; formSetor = true; }}>Editar</button>
              <button class="btn btn-sm btn-fantasma" onclick={() => contar(s)}>Contar empresas</button>
              <button class="btn btn-sm btn-fantasma ml-auto" onclick={() => arquivar(s)}>{s.arquivado_em ? 'Reativar' : 'Arquivar'}</button>
            </div>
          </section>
        {/each}
      </div>
    {/if}
</div>

<FormSetor bind:aberto={formSetor} setor={editando} onsalvo={carregarSetores} />
