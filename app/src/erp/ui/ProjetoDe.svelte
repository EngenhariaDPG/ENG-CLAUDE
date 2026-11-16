<script lang="ts">
  // O projeto do orçamento, do contrato ou da OS (1.2), na tela deles: o link para o projeto, ou,
  // sem projeto, "Ligar a um projeto" (um projeto aberto do mesmo cliente) e, no contrato, "Criar
  // projeto deste contrato". O que veio de um item ligado (o contrato do orçamento) já aparece no
  // projeto sem fazer nada.
  import { chamar, executar, tratarErro } from '../api';
  import type { ResumoProjeto } from '../gerado/api';
  import { ir } from '$lib/rota.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import { STATUS } from '../telas/projetos/comum';

  let { tipo, id, cliente }: { tipo: 'orcamento' | 'contrato' | 'os'; id: number; cliente: string } = $props();
  let projeto = $state<ResumoProjeto | null | undefined>(undefined);
  let abertos = $state<ResumoProjeto[]>([]);
  let escolhido = $state<number | null>(null);

  async function carregar() {
    try {
      projeto = await chamar('projeto_de', { tipo, id });
      if (!projeto) {
        const l = await chamar('projeto_listar', {});
        abertos = l.filter((p) => p.parceiro_nome === cliente && ['planejado', 'em_andamento', 'pausado'].includes(p.status));
      }
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void id;
    carregar();
  });
  async function ligar() {
    if (!escolhido) return;
    const r = await executar('projeto_ligar', { id: escolhido, tipo, alvo_id: id }, 'Ligado ao projeto');
    if (r) projeto = r.resumo;
  }
  async function criarDoContrato() {
    const r = await executar('projeto_do_contrato', { contrato_id: id }, 'Projeto criado');
    if (r) ir(`/projetos/${r.resumo.id}`);
  }
</script>

{#if projeto !== undefined}
  <div class="flex flex-wrap items-center gap-2 rounded-[2px] border border-borda bg-superficie px-3 py-2 text-[13px]">
    <span class="text-texto-2">Projeto:</span>
    {#if projeto}
      <a class="font-medium text-acento hover:underline" href="#/projetos/{projeto.id}">{projeto.codigo} · {projeto.dados.titulo}</a>
      <Badge texto={STATUS[projeto.status][0]} tom={STATUS[projeto.status][1]} />
      <span class="text-[12px] text-texto-3">{projeto.percentual}% feito</span>
    {:else}
      <span class="text-texto-3">nenhum</span>
      {#if abertos.length}
        <select class="input h-7 w-72 text-[12px]" bind:value={escolhido} aria-label="Projeto">
          <option value={null}>— ligar a um projeto de {cliente} —</option>
          {#each abertos as p (p.id)}<option value={p.id}>{p.codigo} · {p.dados.titulo}</option>{/each}
        </select>
        <button class="btn btn-sm" disabled={!escolhido} onclick={ligar}>Ligar</button>
      {/if}
      {#if tipo === 'contrato'}<button class="btn btn-sm" onclick={criarDoContrato}>Criar projeto deste contrato</button>{/if}
    {/if}
  </div>
{/if}
