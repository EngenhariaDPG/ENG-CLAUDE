<script lang="ts">
  // "Mover para outro projeto" (F3-R10, docs/acabamento/fase-3.md): a escolha do projeto do orçamento,
  // do contrato ou da OS, aberta pelo menu de ações da ficha. Lista os projetos abertos do mesmo
  // cliente; com projeto atual, desliga dele e liga no escolhido (o servidor recusa desligar o que
  // entrou por outro item, como o contrato de um orçamento ligado, e diz por quê). No contrato sem
  // projeto, oferece também "Criar projeto deste contrato". Substitui a linha "Projeto: nenhum".
  import { chamar, executar, tratarErro } from '../api';
  import type { ResumoProjeto } from '../gerado/api';
  import { ir } from '$lib/rota.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Modal from '$lib/ui/Modal.svelte';

  let {
    aberto = $bindable(false),
    tipo,
    id,
    cliente,
    atual,
    onmudou,
  }: {
    aberto?: boolean;
    tipo: 'orcamento' | 'contrato' | 'os';
    id: number;
    cliente: number;
    atual: ResumoProjeto | null;
    onmudou: (p: ResumoProjeto | null) => void;
  } = $props();

  let opcoes = $state<ResumoProjeto[]>([]);
  let escolhido = $state<number | null>(null);

  $effect(() => {
    if (!aberto) return;
    escolhido = null;
    chamar('projeto_listar', { parceiro_id: cliente })
      .then((l) => (opcoes = l.filter((p) => p.id !== atual?.id && ['planejado', 'em_andamento', 'pausado'].includes(p.status))))
      .catch(tratarErro);
  });

  async function mover() {
    if (!escolhido) return;
    if (atual && !(await executar('projeto_desligar', { id: atual.id, tipo, alvo_id: id }))) return;
    const r = await executar('projeto_ligar', { id: escolhido, tipo, alvo_id: id }, 'Ligado ao projeto');
    if (r) {
      onmudou(r.resumo);
      aberto = false;
    }
  }
  async function tirar() {
    if (!atual) return;
    if (await executar('projeto_desligar', { id: atual.id, tipo, alvo_id: id }, 'Tirado do projeto')) {
      onmudou(null);
      aberto = false;
    }
  }
  async function criarDoContrato() {
    const r = await executar('projeto_do_contrato', { contrato_id: id }, 'Projeto criado');
    if (r) ir(`/projetos/${r.resumo.id}`);
  }
</script>

<Modal bind:aberto titulo={atual ? 'Mover para outro projeto' : 'Ligar a um projeto'} onenviar={mover}>
  {#if atual}<p class="mb-3 text-[13px] text-texto-2">Hoje está em <b>{atual.codigo} · {atual.dados.titulo}</b>.</p>{/if}
  {#if opcoes.length}
    <Campo rotulo="Projeto do mesmo cliente">
      <select class="input" bind:value={escolhido} aria-label="Projeto">
        <option value={null}>Escolha…</option>
        {#each opcoes as p (p.id)}<option value={p.id}>{p.codigo} · {p.dados.titulo}</option>{/each}
      </select>
    </Campo>
  {:else}
    <p class="text-[13px] text-texto-3">O cliente não tem outro projeto aberto.</p>
  {/if}
  {#snippet rodape()}
    {#if atual}<button class="btn btn-fantasma mr-auto" onclick={tirar}>Tirar do projeto</button>{/if}
    {#if tipo === 'contrato' && !atual}<button class="btn mr-auto" onclick={criarDoContrato}>Criar projeto deste contrato</button>{/if}
    <button class="btn" onclick={() => (aberto = false)}>Voltar</button>
    <button class="btn btn-primario" disabled={!escolhido} onclick={mover}>{atual ? 'Mover' : 'Ligar'}</button>
  {/snippet}
</Modal>
