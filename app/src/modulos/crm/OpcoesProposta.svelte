<script lang="ts">
  // Opções lado a lado na mesma proposta (ADR 0034): duas ou três (básica, completa…). Cada item fica
  // em todas ou numa opção; o total da proposta é o da recomendada e o cliente escolhe no aceite.
  import { moeda } from '$lib/formato';
  import type { OpcaoProposta, Servico, TotalOpcao } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';

  let { opcoes = $bindable(), totais, editavel, servicosComPacotes, onmudou, onpacotes }: {
    opcoes: OpcaoProposta[];
    totais: TotalOpcao[];
    editavel: boolean;
    servicosComPacotes: Servico[];
    onmudou: () => void;
    onpacotes: (s: Servico) => void;
  } = $props();

  function oferecer() {
    opcoes = [
      { nome: 'Básica', descricao: null, recomendada: false },
      { nome: 'Completa', descricao: null, recomendada: true },
    ];
    onmudou();
  }
  function recomendar(i: number) {
    opcoes = opcoes.map((o, k) => ({ ...o, recomendada: k === i }));
    onmudou();
  }
  function tirar(i: number) {
    const resto = opcoes.filter((_, k) => k !== i);
    if (resto.length && !resto.some((o) => o.recomendada)) resto[0].recomendada = true;
    opcoes = resto.length < 2 ? [] : resto;
    onmudou();
  }
</script>

<div class="border-t border-borda p-3">
  {#if !opcoes.length}
    <div class="flex flex-wrap items-center gap-2 text-[13px] text-texto-2">
      <span class="mr-auto">Ofereça opções lado a lado (básica, completa…): o cliente escolhe uma no aceite.</span>
      {#if editavel}
        {#each servicosComPacotes as s (s.id)}
          <button class="btn btn-sm" onclick={() => onpacotes(s)}>Opções pelos pacotes de {s.nome}</button>
        {/each}
        <button class="btn btn-sm" onclick={oferecer}><Icone nome="mais" tamanho={13} />Oferecer opções</button>
      {/if}
    </div>
  {:else}
    <div class="rotulo">Opções <span class="font-normal text-texto-3">— os itens sem opção entram em todas; o total da proposta é o da recomendada</span></div>
    <table class="tabela">
      <thead><tr><th class="w-8">Nº</th><th>Nome</th><th>O que muda</th><th class="text-center">Recomendada</th><th class="num">Total</th>{#if editavel}<th></th>{/if}</tr></thead>
      <tbody>
        {#each opcoes as o, i (i)}
          {@const t = totais.find((x) => x.numero === i + 1)}
          <tr>
            <td class="font-mono text-texto-3">{i + 1}</td>
            <td><input class="input h-7" disabled={!editavel} bind:value={o.nome} oninput={onmudou} placeholder="Ex.: Completa" /></td>
            <td><input class="input h-7" disabled={!editavel} value={o.descricao ?? ''} oninput={(e) => { o.descricao = e.currentTarget.value || null; onmudou(); }} placeholder="Ex.: inclui o teste hidrostático" /></td>
            <td class="text-center"><input type="radio" name="opcao-recomendada" disabled={!editavel} checked={o.recomendada} onchange={() => recomendar(i)} aria-label="Recomendada" /></td>
            <td class="num whitespace-nowrap font-medium">{t ? moeda(t.total) : '—'}{#if t && !t.itens}<div class="text-[11px] font-normal text-alerta">sem itens</div>{/if}</td>
            {#if editavel}<td class="num"><button class="btn btn-fantasma btn-sm text-perigo" aria-label="Tirar a opção" onclick={() => tirar(i)}><Icone nome="lixo" tamanho={13} /></button></td>{/if}
          </tr>
        {/each}
      </tbody>
    </table>
    {#if editavel}
      <div class="mt-2 flex gap-2">
        {#if opcoes.length < 3}<button class="btn btn-sm" onclick={() => { opcoes = [...opcoes, { nome: `Opção ${opcoes.length + 1}`, descricao: null, recomendada: false }]; onmudou(); }}><Icone nome="mais" tamanho={13} />Acrescentar opção</button>{/if}
        <button class="btn btn-fantasma btn-sm" onclick={() => { opcoes = []; onmudou(); }}>Tirar as opções</button>
      </div>
    {/if}
  {/if}
</div>
