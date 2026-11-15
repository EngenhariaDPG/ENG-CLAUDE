<script lang="ts">
  // Composição interna do preço (2.9): horas × custo da hora + despesas, impostos e margem →
  // preço sugerido; e o que sobra no preço que está na proposta. Não sai no documento.
  import { chamar, executar } from '$lib/api';
  import { onMount } from 'svelte';
  import { moeda } from '$lib/formato';
  import type { Composicao, Precificacao, PropostaCompleta } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';
  import Kpi from '$lib/ui/Kpi.svelte';

  let { pc, onsalvo }: { pc: PropostaCompleta; onsalvo: (r: PropostaCompleta) => void } = $props();

  const vazio = (): Composicao => ({ horas: [{ etapa: 'Elaboração', horas: '' as unknown as number }], custo_hora: null, despesas: [], impostos_pct: 6, margem_pct: 30 });
  let c = $state<Composicao>(pc.proposta.composicao ? structuredClone($state.snapshot(pc.proposta.composicao)) : vazio());
  let sujo = $state(false);
  const p = $derived<Precificacao | null>(pc.preco);

  const num = (v: unknown) => {
    const t = String(v ?? '').trim().replace(/\./g, '').replace(',', '.');
    return t === '' ? 0 : Number(t);
  };
  async function salvar() {
    const dados = {
      horas: c.horas.filter((h) => h.etapa.trim() || num(h.horas)).map((h) => ({ etapa: h.etapa, horas: String(num(h.horas)) })),
      custo_hora: c.custo_hora == null || String(c.custo_hora).trim() === '' ? null : String(num(c.custo_hora)),
      despesas: c.despesas.filter((d) => d.descricao.trim() || num(d.valor)).map((d) => ({ descricao: d.descricao, valor: String(num(d.valor)) })),
      impostos_pct: String(num(c.impostos_pct)),
      margem_pct: String(num(c.margem_pct)),
    };
    const r = await executar('proposta_composicao', { id: pc.proposta.id, composicao: dados }, 'Composição do preço salva');
    if (r) { sujo = false; onsalvo(r); }
  }
  const m = () => (sujo = true);
  // a margem mínima do escritório (Configurações → Comercial)
  let minima = $state<number | null>(null);
  onMount(() => {
    chamar('sistema_preferencias').then((x) => (minima = x.vendas.margem_minima_pct)).catch(() => {});
  });
  const abaixoDaMinima = $derived(!!p && !p.prejuizo && minima !== null && p.margem_real_pct !== null && Number(p.margem_real_pct) < minima);
</script>

{#if p}
  <div class="grid grid-cols-2 gap-3 p-4 pb-0 lg:grid-cols-4">
    <Kpi rotulo="Custo" valor={moeda(p.custo_total)} detalhe="{Number(p.horas).toLocaleString('pt-BR')} h × {moeda(p.custo_hora)} + {moeda(p.despesas)}" />
    <Kpi rotulo="Preço sugerido" valor={p.preco_sugerido ? moeda(p.preco_sugerido) : '—'} detalhe="{Number(p.impostos_pct).toLocaleString('pt-BR')}% impostos · {Number(p.margem_pct).toLocaleString('pt-BR')}% margem" />
    <Kpi rotulo="Preço da proposta" valor={moeda(p.preco)} detalhe="impostos {moeda(p.impostos)}" />
    <Kpi rotulo="Sobra" valor={moeda(p.lucro)} tom={p.prejuizo ? 'perigo' : Number(p.margem_real_pct ?? 0) < Number(p.margem_pct) ? 'alerta' : 'ok'} detalhe={p.margem_real_pct !== null ? `${Number(p.margem_real_pct).toLocaleString('pt-BR')}% do preço` : ''} />
  </div>
  {#if p.prejuizo}<p class="mx-4 mt-3 rounded-[2px] border border-perigo/30 bg-perigo-suave px-3 py-2 text-[13px] text-perigo">Este preço não paga o custo e os impostos.</p>{/if}
  {#if abaixoDaMinima}<p class="mx-4 mt-3 rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-[13px] text-alerta">Sobra {Number(p.margem_real_pct).toLocaleString('pt-BR')}% do preço, abaixo da margem mínima do escritório ({minima}%). Antes de baixar o preço, tente tirar escopo ou dividir em etapas.</p>{/if}
{/if}

<div class="grid gap-4 p-4 lg:grid-cols-2">
  <div>
    <div class="rotulo">Horas por etapa</div>
    {#each c.horas as h, i (i)}
      <div class="mb-1 flex gap-1">
        <input class="input h-8 flex-1" bind:value={h.etapa} oninput={m} placeholder="Etapa" />
        <input class="input h-8 w-20 text-right font-mono" inputmode="decimal" bind:value={h.horas} oninput={m} placeholder="h" />
        <button class="btn btn-fantasma btn-sm" aria-label="Tirar" onclick={() => { c.horas = c.horas.filter((_, k) => k !== i); m(); }}><Icone nome="lixo" tamanho={13} /></button>
      </div>
    {/each}
    <button class="btn btn-fantasma btn-sm" onclick={() => { c.horas.push({ etapa: '', horas: '' as unknown as number }); m(); }}><Icone nome="mais" tamanho={13} />Etapa</button>
    <label class="mt-3 flex flex-col"><span class="rotulo">Custo da hora (vazio = o do escritório)</span>
      <input class="input h-8 w-40 text-right font-mono" inputmode="decimal" value={c.custo_hora ?? ''} oninput={(e) => { c.custo_hora = (e.target as HTMLInputElement).value; m(); }} placeholder={p ? String(p.custo_hora) : ''} />
    </label>
  </div>
  <div>
    <div class="rotulo">Despesas diretas</div>
    {#each c.despesas as d, i (i)}
      <div class="mb-1 flex gap-1">
        <input class="input h-8 flex-1" bind:value={d.descricao} oninput={m} placeholder="Deslocamento, ART, ensaio…" />
        <input class="input h-8 w-28 text-right font-mono" inputmode="decimal" bind:value={d.valor} oninput={m} placeholder="R$" />
        <button class="btn btn-fantasma btn-sm" aria-label="Tirar" onclick={() => { c.despesas = c.despesas.filter((_, k) => k !== i); m(); }}><Icone nome="lixo" tamanho={13} /></button>
      </div>
    {/each}
    <button class="btn btn-fantasma btn-sm" onclick={() => { c.despesas.push({ descricao: '', valor: '' as unknown as number }); m(); }}><Icone nome="mais" tamanho={13} />Despesa</button>
    <div class="mt-3 flex gap-3">
      <label class="flex flex-col"><span class="rotulo">Impostos (%)</span><input class="input h-8 w-24 text-right font-mono" inputmode="decimal" bind:value={c.impostos_pct} oninput={m} /></label>
      <label class="flex flex-col"><span class="rotulo">Margem desejada (%)</span><input class="input h-8 w-24 text-right font-mono" inputmode="decimal" bind:value={c.margem_pct} oninput={m} /></label>
    </div>
  </div>
</div>
<div class="flex items-center justify-between border-t border-borda px-4 py-3">
  <span class="text-[12px] text-texto-3">Interno: não aparece no documento.</span>
  <button class="btn btn-primario btn-sm" disabled={!sujo} onclick={salvar}>Calcular e salvar</button>
</div>
