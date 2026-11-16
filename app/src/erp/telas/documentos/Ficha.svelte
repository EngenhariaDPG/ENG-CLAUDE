<script lang="ts">
  // A ficha do documento (tipo, título, nº, emissão, validade, de quem é, observações): a mesma no
  // "Novo documento" e na tela do documento. "De quem" escolhe a empresa, um cliente ou fornecedor,
  // um projeto, um contrato, uma OS ou um orçamento (com busca); quando a tela já sabe (anexar pelo contrato),
  // vem travado (`travado`) e mostra só o nome.
  import { untrack } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { AlvoDocumento, DadosDocumento } from '../../gerado/api';
  import { entradas } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import { ALVOS, TIPOS } from './comum';

  let {
    dados = $bindable(),
    travado = false,
    alvoNome = '',
    erros = {},
  }: { dados: DadosDocumento; travado?: boolean; alvoNome?: string; erros?: Record<string, string> } = $props();

  let busca = $state('');
  let opcoes = $state<[number, string][]>([]);
  let espera: ReturnType<typeof setTimeout> | undefined;

  /** As opções de "de quem" pela busca (até 50). Monta numa variável local e grava uma vez só:
   *  ler `opcoes` aqui dentro faria o efeito abaixo rodar de novo sem parar. */
  async function carregar(alvo: AlvoDocumento) {
    const b = busca.trim() || null;
    let l: [number, string][] = [];
    try {
      if (alvo === 'parceiro') l = (await chamar('parceiro_listar', { busca: b })).map((p) => [p.id, p.nome_fantasia || p.nome]);
      else if (alvo === 'contrato') l = (await chamar('contrato_listar', { busca: b })).map((c) => [c.id, `${c.codigo} · ${c.titulo} · ${c.parceiro_nome}`]);
      else if (alvo === 'os') l = (await chamar('os_listar', { busca: b })).map((o) => [o.id, `${o.codigo} · ${o.titulo} · ${o.parceiro_nome}`]);
      else if (alvo === 'projeto') l = (await chamar('projeto_listar', { busca: b })).map((p) => [p.id, `${p.codigo} · ${p.dados.titulo} · ${p.parceiro_nome}`]);
      else if (alvo === 'orcamento') l = (await chamar('orcamento_listar', { busca: b })).map((o) => [o.id, `${o.codigo} rev. ${o.revisao} · ${o.titulo} · ${o.parceiro_nome}`]);
      opcoes = l.slice(0, 50);
    } catch (e) {
      tratarErro(e);
    }
  }
  // recarrega quando muda o "de quem" (a busca recarrega pelo campo, com espera)
  $effect(() => {
    const alvo = dados.alvo;
    if (!travado) untrack(() => carregar(alvo));
  });
  function mudouAlvo() {
    dados.alvo_id = null;
    busca = '';
  }
</script>

<div class="grid gap-3 sm:grid-cols-2">
  <Campo rotulo="Tipo" obrigatorio>
    <select class="input" bind:value={dados.tipo}>
      {#each entradas(TIPOS) as [v, r] (v)}<option value={v}>{r}</option>{/each}
    </select>
  </Campo>
  <Campo rotulo="Número" dica="Da ART, do laudo, da nota…">
    <input class="input" bind:value={dados.numero} maxlength="80" />
  </Campo>
  <Campo rotulo="Título" obrigatorio erro={erros.titulo} classe="sm:col-span-2">
    <input class="input" bind:value={dados.titulo} maxlength="200" placeholder="Ex.: Laudo NR-13 da caldeira 2" />
  </Campo>
  <Campo rotulo="Emitido em">
    <input class="input" type="date" bind:value={dados.emitido_em} />
  </Campo>
  <Campo rotulo="Vale até" erro={erros.validade} dica="Vazio = não vence. Avisa 30 dias antes.">
    <input class="input" type="date" bind:value={dados.validade} />
  </Campo>
  {#if travado}
    <Campo rotulo="De quem" classe="sm:col-span-2"><div class="py-1.5 text-[13px]">{alvoNome || ALVOS[dados.alvo]}</div></Campo>
  {:else}
    <Campo rotulo="De quem" obrigatorio>
      <select class="input" bind:value={dados.alvo} onchange={mudouAlvo}>
        {#each entradas(ALVOS) as [v, r] (v)}<option value={v}>{r}</option>{/each}
      </select>
    </Campo>
    {#if dados.alvo !== 'empresa'}
      <Campo rotulo="Qual" obrigatorio erro={erros.alvo_id}>
        <input class="input mb-1" placeholder="Buscar…" bind:value={busca} oninput={() => { clearTimeout(espera); espera = setTimeout(() => carregar(dados.alvo), 300); }} />
        <select class="input" bind:value={dados.alvo_id}>
          <option value={null}>— escolha —</option>
          {#if dados.alvo_id && !opcoes.some(([id]) => id === dados.alvo_id)}<option value={dados.alvo_id}>{alvoNome || `nº ${dados.alvo_id}`}</option>{/if}
          {#each opcoes as [id, r] (id)}<option value={id}>{r}</option>{/each}
        </select>
      </Campo>
    {/if}
  {/if}
  <Campo rotulo="Observações" classe="sm:col-span-2">
    <textarea class="input" rows="2" bind:value={dados.observacoes}></textarea>
  </Campo>
</div>
