<script lang="ts">
  // A conta de uma opção (só para você — nada disso vai para a proposta): preço, imposto, custo,
  // lucro, a margem de verdade e os avisos.
  import type { TotaisOpcao } from '../../gerado/api';
  import { moeda, pct } from '$lib/formato';

  let { t, impostos }: { t: TotaisOpcao | null; impostos: string } = $props();
  const linhas = $derived(
    t
      ? [
          ['Preço para o cliente', moeda(t.preco), 'font-semibold'],
          [`Impostos (${pct(impostos)})`, `− ${moeda(t.impostos)}`, ''],
          ['Custo', `− ${moeda(t.custo)}`, ''],
          ['Lucro', moeda(t.lucro), Number(t.lucro) < 0 ? 'text-perigo font-semibold' : 'text-ok font-semibold'],
        ]
      : [],
  );
</script>

<section class="card p-4 text-[13px]">
  <div class="rotulo mb-2">A conta (só para você)</div>
  {#if !t}
    <p class="text-texto-3">Calculando…</p>
  {:else}
    <dl class="space-y-1">
      {#each linhas as [r, v, c] (r)}<div class="flex justify-between gap-3"><dt class="text-texto-2">{r}</dt><dd class="num {c}">{v}</dd></div>{/each}
    </dl>
    <div class="mt-3 flex justify-between border-t border-borda pt-2"><span class="text-texto-2">Margem de verdade</span><span class="num font-medium">{t.margem_percentual ? pct(t.margem_percentual) : '—'}</span></div>
    <div class="flex justify-between"><span class="text-texto-2">Horas de trabalho</span><span class="num">{Number(t.horas).toLocaleString('pt-BR')} h</span></div>
    {#if t.avisos.length}<ul class="mt-3 space-y-1 text-[12px] text-alerta">{#each t.avisos as a (a)}<li>• {a}</li>{/each}</ul>{/if}
  {/if}
</section>
