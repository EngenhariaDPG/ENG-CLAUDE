<script lang="ts">
  // Os orçamentos, contratos e OS do projeto (1.2). O ligado à mão pode ser desligado; o que veio
  // dele (o contrato do orçamento, as OS do contrato) aparece com "veio de outro". "Ligar" escolhe um
  // item do mesmo cliente que ainda não está em projeto nenhum; "Novo orçamento" e "Nova OS" já
  // nascem ligados.
  import { criar } from '../../criar.svelte';
  import { chamar, executar, tratarErro } from '../../api';
  import type { ProjetoCompleto } from '../../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import { ITEM } from './comum';

  let { projeto, onmudou }: { projeto: ProjetoCompleto; onmudou: (p: ProjetoCompleto) => void } = $props();
  let tipo = $state<'orcamento' | 'contrato' | 'os'>('orcamento');
  let opcoes = $state<[number, string][]>([]);
  let escolhido = $state<number | null>(null);
  const fechado = $derived(projeto.resumo.arquivado || projeto.resumo.status === 'cancelado');

  /** Os itens do mesmo cliente que ainda não estão em projeto (o servidor confere de novo ao ligar). */
  async function carregar(t: typeof tipo) {
    const cliente = projeto.resumo.parceiro_nome;
    const ja = new Set(projeto.itens.filter((i) => i.tipo === t).map((i) => i.id));
    try {
      let l: [number, string, string][] = [];
      if (t === 'orcamento') l = (await chamar('orcamento_listar', {})).map((o) => [o.id, `${o.codigo} rev. ${o.revisao} · ${o.titulo}`, o.parceiro_nome]);
      else if (t === 'contrato') l = (await chamar('contrato_listar', {})).map((c) => [c.id, `${c.codigo} · ${c.titulo}`, c.parceiro_nome]);
      else l = (await chamar('os_listar', {})).map((o) => [o.id, `${o.codigo} · ${o.titulo}`, o.parceiro_nome]);
      opcoes = l.filter(([id, , p]) => p === cliente && !ja.has(id)).map(([id, r]) => [id, r]);
      escolhido = null;
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void projeto;
    if (!fechado) carregar(tipo);
  });

  async function ligar() {
    if (!escolhido) return;
    const r = await executar('projeto_ligar', { id: projeto.resumo.id, tipo, alvo_id: escolhido }, 'Ligado ao projeto');
    if (r) onmudou(r);
  }
  async function desligar(t: string, id: number) {
    const r = await executar('projeto_desligar', { id: projeto.resumo.id, tipo: t, alvo_id: id }, 'Desligado do projeto');
    if (r) onmudou(r);
  }
</script>

<section class="card">
  <div class="card-titulo">
    Orçamentos, contratos e OS
    {#if !fechado}
      <div class="ml-auto flex gap-1.5 font-normal">
        <button class="btn btn-sm" onclick={() => criar('orcamento', { projeto: projeto.resumo.id })}>Novo orçamento</button>
        <button class="btn btn-sm" onclick={() => criar('os', { projeto: projeto.resumo.id })}>Nova OS</button>
      </div>
    {/if}
  </div>
  <table class="tabela">
    <tbody>
      {#each projeto.itens as i (`${i.tipo}${i.id}`)}
        <tr class="clicavel" onclick={() => ir(`${ITEM[i.tipo][1]}/${i.id}`)}>
          <td class="w-24 t-legenda text-texto-2">{ITEM[i.tipo][0]}</td>
          <td class="font-mono t-legenda whitespace-nowrap">{i.codigo}</td>
          <td class="font-medium">{i.titulo}</td>
          <td><Badge texto={i.status.replace('_', ' ')} tom="cinza" /></td>
          <td class="t-legenda whitespace-nowrap text-texto-2">{i.data ? dataBr(i.data) : ''}{i.fim ? ` a ${dataBr(i.fim)}` : ''}</td>
          <td class="text-right">
            {#if i.ligado && !fechado}
              <button class="btn btn-fantasma btn-sm" onclick={(ev) => { ev.stopPropagation(); desligar(i.tipo, i.id); }}>Desligar</button>
            {:else if !i.ligado}<span class="t-legenda text-texto-3">veio de outro</span>{/if}
          </td>
        </tr>
      {:else}
        <tr><td class="py-4 text-center t-texto text-texto-3">Nada ligado ainda. Ligue o orçamento (o contrato e as OS que vierem dele entram sozinhos) ou crie um novo aqui.</td></tr>
      {/each}
    </tbody>
  </table>
  {#if !fechado}
    <div class="flex flex-wrap items-center gap-2 border-t border-borda px-4 py-2.5 t-texto">
      <span class="text-texto-2">Ligar um que já existe:</span>
      <select class="input w-36" bind:value={tipo} aria-label="Tipo">
        <option value="orcamento">Orçamento</option><option value="contrato">Contrato</option><option value="os">OS</option>
      </select>
      <select class="input w-96" bind:value={escolhido} aria-label="Qual">
        <option value={null}>{opcoes.length ? '— escolha —' : `nenhum livre de ${projeto.resumo.parceiro_nome}`}</option>
        {#each opcoes as [id, r] (id)}<option value={id}>{r}</option>{/each}
      </select>
      <button class="btn btn-primario btn-sm" disabled={!escolhido} onclick={ligar}>Ligar</button>
    </div>
  {/if}
</section>
