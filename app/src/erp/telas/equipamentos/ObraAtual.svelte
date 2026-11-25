<script lang="ts">
  // A obra do equipamento (F8-R01 e F8-R02): onde está agora, a liberação inicial, a periodicidade e a
  // próxima inspeção, com as ações "Levar a uma obra" (fecha a anterior), "Marcar a saída" (as
  // inspeções param) e "Corrigir" (a entrada, a liberação ou a periodicidade). Embaixo, as obras
  // por onde ele já passou.
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../../api';
  import type { EquipamentoCompleto, Estadia, Periodicidade, ResumoObra } from '../../gerado/api';
  import { data as dataBr, hojeISO } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import { periodicidade, SITUACAO, UNIDADES } from './comum';

  let { e, onmudou }: { e: EquipamentoCompleto; onmudou: (r: EquipamentoCompleto) => void } = $props();
  const r = $derived(e.resumo);
  const atual = $derived(e.obras.find((o) => !o.saida) ?? null);
  let obras = $state<ResumoObra[]>([]);
  onMount(() => {
    chamar('obra_listar', {}).then((l) => (obras = l), tratarErro);
  });

  // a janela aberta: levar, saída ou corrigir
  let janela = $state<'levar' | 'saida' | 'corrigir' | null>(null);
  // a janela (Modal) aberta; o Esc e o ✕ fecham por aqui
  let aberta = $state(false);
  let obraId = $state<number | null>(null);
  let entrada = $state('');
  let liberacao = $state(hojeISO());
  let saida = $state(hojeISO());
  let p = $state<Periodicidade>({ numero: 1, unidade: 'meses' });

  function abrir(qual: 'levar' | 'saida' | 'corrigir', s: Estadia | null = null) {
    janela = qual;
    aberta = true;
    obraId = null;
    entrada = s?.entrada ?? '';
    liberacao = s?.liberacao_inicial ?? hojeISO();
    saida = hojeISO();
    p = structuredClone($state.snapshot(s?.periodicidade ?? e.tipo.dados.periodicidade));
    corrigindo = s;
  }
  let corrigindo = $state<Estadia | null>(null);

  async function confirmar() {
    let res: EquipamentoCompleto | null = null;
    if (janela === 'levar' && obraId) {
      res = await executar('equipamento_levar', { id: r.id, ida: { obra_id: obraId, entrada: entrada || null, liberacao_inicial: liberacao, periodicidade: p } }, 'Equipamento na obra');
    } else if (janela === 'saida') {
      res = await executar('equipamento_retirar', { id: r.id, saida }, 'Saída marcada: as inspeções param');
    } else if (janela === 'corrigir' && corrigindo) {
      res = await executar('equipamento_corrigir_obra', { estadia_id: corrigindo.id, entrada: entrada || null, liberacao_inicial: liberacao, periodicidade: p }, 'Obra corrigida');
    }
    if (res) {
      aberta = false;
      onmudou(res);
    }
  }
  const TITULO = { levar: 'Levar a uma obra', saida: 'Marcar a saída da obra', corrigir: 'Corrigir a liberação e a periodicidade' };
</script>

<div class="t-cartao space-y-3" data-obra-atual>
  {#if atual}
    <div class="flex flex-wrap items-start justify-between gap-3">
      <div>
        <p class="t-legenda text-texto-3">Está na obra</p>
        <a class="font-medium hover:underline" href="#/obras/{atual.obra_id}">{atual.obra_nome}</a>
        {#if atual.construtora}<span class="t-legenda text-texto-2"> · {atual.construtora}</span>{/if}
        <p class="t-legenda text-texto-2">Liberação inicial em {dataBr(atual.liberacao_inicial)} · {periodicidade(atual.periodicidade)}</p>
      </div>
      <div class="text-right">
        <p class="t-legenda text-texto-3">Próxima inspeção</p>
        <p class="font-medium" data-proxima>{r.proxima ? dataBr(r.proxima) : '—'}
          {#if r.situacao}<Badge texto={SITUACAO[r.situacao][0]} tom={SITUACAO[r.situacao][1]} />{/if}</p>
        {#if r.ultima_inspecao}<p class="t-legenda text-texto-3">Última em {dataBr(r.ultima_inspecao)}</p>{/if}
      </div>
    </div>
    <div class="flex flex-wrap gap-2">
      <button class="btn" onclick={() => abrir('corrigir', atual)}>Corrigir</button>
      <button class="btn" onclick={() => abrir('saida')}>Marcar a saída</button>
      <button class="btn" onclick={() => abrir('levar')}>Levar a outra obra</button>
    </div>
  {:else}
    <p class="t-texto text-texto-2">Fora de obra: sem inspeções. Leve o equipamento a uma obra com a data da liberação inicial.</p>
    {#if !r.arquivado}<button class="btn btn-primario" onclick={() => abrir('levar')}>Levar a uma obra</button>{/if}
  {/if}

  {#if e.obras.length}
    <table class="tabela" data-historico-obras>
      <thead><tr><th>Obra</th><th>Entrada</th><th>Liberação inicial</th><th>Periodicidade</th><th>Saída</th><th></th></tr></thead>
      <tbody>
        {#each e.obras as s (s.id)}
          <tr>
            <td><a class="hover:underline" href="#/obras/{s.obra_id}">{s.obra_nome}</a>{#if s.construtora}<span class="t-legenda text-texto-3"> · {s.construtora}</span>{/if}</td>
            <td class="t-legenda">{dataBr(s.entrada)}</td>
            <td class="t-legenda">{dataBr(s.liberacao_inicial)}</td>
            <td class="t-legenda">{periodicidade(s.periodicidade)}</td>
            <td class="t-legenda">{s.saida ? dataBr(s.saida) : 'está lá'}</td>
            <td class="text-right">{#if s.saida}<button class="btn btn-fantasma" onclick={() => abrir('corrigir', s)}>Corrigir</button>{/if}</td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
</div>

<Modal bind:aberto={aberta} titulo={janela ? TITULO[janela] : ''} onenviar={confirmar}>
  <div class="grade-form">
    {#if janela === 'levar'}
      <Campo rotulo="Obra" obrigatorio classe="inteiro" dica="A obra nova se cria em Equipamentos → Obras">
        <select class="input" bind:value={obraId}>
          <option value={null}>Escolha a obra</option>
          {#each obras.filter((o) => o.id !== atual?.obra_id) as o (o.id)}<option value={o.id}>{o.dados.nome}{o.dados.construtora ? ` · ${o.dados.construtora}` : ''}</option>{/each}
        </select>
      </Campo>
      {#if atual}<p class="inteiro t-legenda text-texto-2">A obra atual ({atual.obra_nome}) fecha com a saída na data de entrada na nova.</p>{/if}
    {/if}
    {#if janela === 'saida'}
      <Campo rotulo="Data da saída" obrigatorio><input class="input" type="date" bind:value={saida} /></Campo>
    {:else}
      <Campo rotulo="Entrada na obra" dica="Vazia = a liberação inicial"><input class="input" type="date" bind:value={entrada} /></Campo>
      <Campo rotulo="Liberação inicial" obrigatorio dica="A periodicidade conta daqui"><input class="input" type="date" bind:value={liberacao} /></Campo>
      <Campo rotulo="Inspeção a cada" classe="inteiro">
        <div class="flex gap-2">
          <input class="input w-24" type="number" min="1" max="999" bind:value={p.numero} aria-label="Quantos" />
          <select class="input w-40" bind:value={p.unidade} aria-label="Unidade">
            {#each UNIDADES as [u, rot] (u)}<option value={u}>{rot}</option>{/each}
          </select>
        </div>
      </Campo>
    {/if}
  </div>
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberta = false)}>Cancelar</button>
    <button class="btn btn-primario" disabled={janela === 'levar' && !obraId} onclick={confirmar}>Confirmar</button>
  {/snippet}
</Modal>
