<script lang="ts">
  // Parcelas livres: quantas quiser, em % ou valor, e quando vence (2.9).
  import { moeda } from '$lib/formato';
  import { valoresParcelas } from './proposta';
  import type { ParcelaProposta } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';

  let { parcelas = $bindable(), total, editavel, onmudou }: { parcelas: ParcelaProposta[]; total: number; editavel: boolean; onmudou: () => void } = $props();

  const valores = $derived(valoresParcelas(parcelas, total));
  const soma = $derived(valores.reduce((a, b) => a + b, 0));
  const somaPct = $derived(parcelas.reduce((s, p) => s + Number(p.percentual ?? 0), 0));

  function tipo(p: ParcelaProposta): 'pct' | 'valor' {
    return p.valor != null && p.valor !== '' ? 'valor' : 'pct';
  }
  function trocar(p: ParcelaProposta, t: 'pct' | 'valor') {
    if (t === 'valor') { p.valor = p.valor ?? '0'; p.percentual = null; } else { p.percentual = p.percentual ?? 0; p.valor = null; }
    onmudou();
  }
  function preset(pcts: number[], nomes: string[], quando: string[]) {
    parcelas = pcts.map((x, i) => ({ descricao: nomes[i], percentual: x, valor: null, quando: quando[i] }));
    onmudou();
  }
  function mensal() {
    const n = Number(prompt('Quantas parcelas mensais?', '6'));
    if (!n || n < 1 || n > 60) return;
    const pct = Math.floor((100 / n) * 100) / 100;
    parcelas = Array.from({ length: n }, (_, i) => ({ descricao: `Parcela ${i + 1}/${n}`, percentual: i === n - 1 ? Math.round((100 - pct * (n - 1)) * 100) / 100 : pct, valor: null, quando: i === 0 ? 'no aceite' : `${i * 30} dias após o aceite` }));
    onmudou();
  }
</script>

<table class="tabela">
  <thead><tr><th>Parcela</th><th class="w-36">%/Valor</th><th>Quando</th><th class="num">Valor</th>{#if editavel}<th></th>{/if}</tr></thead>
  <tbody>
    {#each parcelas as p, i (i)}
      <tr>
        <td><input class="input h-7" disabled={!editavel} bind:value={p.descricao} oninput={onmudou} placeholder="Ex.: Entrada" /></td>
        <td>
          <div class="flex gap-1">
            <select class="input h-7 w-14 px-1" disabled={!editavel} value={tipo(p)} onchange={(e) => trocar(p, (e.target as HTMLSelectElement).value as 'pct' | 'valor')}><option value="pct">%</option><option value="valor">R$</option></select>
            {#if tipo(p) === 'pct'}
              <input class="input h-7 w-16 text-right font-mono" inputmode="decimal" disabled={!editavel} value={p.percentual ?? ''} oninput={(e) => { p.percentual = (e.target as HTMLInputElement).value.replace(',', '.'); onmudou(); }} />
            {:else}
              <input class="input h-7 w-24 text-right font-mono" inputmode="decimal" disabled={!editavel} value={p.valor ?? ''} oninput={(e) => { p.valor = (e.target as HTMLInputElement).value.replace(/\./g, '').replace(',', '.'); onmudou(); }} />
            {/if}
          </div>
        </td>
        <td><input class="input h-7" disabled={!editavel} bind:value={p.quando} oninput={onmudou} placeholder="no aceite, na entrega…" /></td>
        <td class="num font-mono">{moeda(valores[i] ?? 0)}</td>
        {#if editavel}<td class="num"><button class="btn btn-fantasma btn-sm text-perigo" aria-label="Tirar" onclick={() => { parcelas = parcelas.filter((_, k) => k !== i); onmudou(); }}><Icone nome="lixo" tamanho={13} /></button></td>{/if}
      </tr>
    {:else}
      <tr><td colspan="5" class="py-4 text-center text-[13px] text-texto-3">Sem parcelas: o documento mostra só o texto das condições.</td></tr>
    {/each}
  </tbody>
  {#if parcelas.length}
    <tfoot><tr><td colspan="3" class="text-right text-[12px] {somaPct > 100 || Math.abs(soma - total) > 0.01 ? 'text-alerta' : 'text-texto-3'}">
      {somaPct > 0 ? `${somaPct.toLocaleString('pt-BR')}% · ` : ''}{Math.abs(soma - total) > 0.01 ? `soma ${moeda(soma)} de ${moeda(total)}` : 'fecha o total'}
    </td><td class="num font-mono font-semibold">{moeda(soma)}</td>{#if editavel}<td></td>{/if}</tr></tfoot>
  {/if}
</table>
{#if editavel}
  <div class="flex flex-wrap gap-1.5 border-t border-borda p-3">
    <button class="btn btn-sm" onclick={() => { parcelas = [...parcelas, { descricao: '', percentual: null, valor: null, quando: '' }]; onmudou(); }}><Icone nome="mais" tamanho={13} />Parcela</button>
    <button class="btn btn-fantasma btn-sm" onclick={() => preset([100], ['À vista'], ['no aceite'])}>À vista</button>
    <button class="btn btn-fantasma btn-sm" onclick={() => preset([50, 50], ['Entrada', 'Saldo'], ['no aceite', 'na entrega'])}>50/50</button>
    <button class="btn btn-fantasma btn-sm" onclick={() => preset([30, 40, 30], ['Entrada', 'Etapa intermediária', 'Entrega final'], ['no aceite', 'na entrega do projeto básico', 'na entrega final'])}>30/40/30</button>
    <button class="btn btn-fantasma btn-sm" onclick={mensal}>Mensal…</button>
  </div>
{/if}
