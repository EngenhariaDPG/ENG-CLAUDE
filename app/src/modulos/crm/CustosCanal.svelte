<script lang="ts">
  // Quanto se gastou em anúncio por canal e mês (para o custo por venda).
  import { chamar } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { moeda, paraDecimal } from '$lib/formato';
  import type { CustoCanal } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { CANAIS_ENTRADA } from './FormEntrada.svelte';

  let { aberto = $bindable(false), lista, onmudou }: { aberto?: boolean; lista: CustoCanal[]; onmudou: () => void } = $props();
  // svelte-ignore state_referenced_locally
  let custos = $state(lista);
  const mesAtual = new Date().toISOString().slice(0, 7);
  let d = $state({ mes: mesAtual, canal: 'google', anuncio: '', valor: '' });
  const form = new Formulario(async () => {
    custos = await chamar('entrada_custo_salvar', { custo: { mes: `${d.mes}-01`, canal: d.canal, anuncio: d.anuncio, valor: paraDecimal(d.valor) ?? '0' } });
    toast.ok('Custo gravado');
    d = { ...d, anuncio: '', valor: '' };
    onmudou();
  });
</script>

<FormModal bind:aberto titulo="Custos de anúncio por canal" {form} rotulo="Gravar">
  <Campo rotulo="Mês"><input class="input" type="month" bind:value={d.mes} /></Campo>
  <Campo rotulo="Canal">
    <select class="input" bind:value={d.canal}>{#each Object.entries(CANAIS_ENTRADA) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
  </Campo>
  <Campo rotulo="Anúncio ou campanha" dica="vazio = o canal todo"><input class="input" bind:value={d.anuncio} /></Campo>
  <Campo rotulo="Quanto gastou no mês" erro={form.de('valor', 'Valor inválido')}><input class="input" bind:value={d.valor} placeholder="R$" /></Campo>
  {#if custos.length}
    <table class="tabela inteiro mt-2 text-[12px]">
      <thead><tr><th>Mês</th><th>Canal</th><th>Anúncio</th><th class="num">Valor</th></tr></thead>
      <tbody>
        {#each custos as c (`${c.mes}-${c.canal}-${c.anuncio}`)}
          <tr><td>{c.mes.slice(5, 7)}/{c.mes.slice(0, 4)}</td><td>{CANAIS_ENTRADA[c.canal as keyof typeof CANAIS_ENTRADA] ?? c.canal}</td><td>{c.anuncio || '—'}</td><td class="num">{moeda(c.valor)}</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
</FormModal>
