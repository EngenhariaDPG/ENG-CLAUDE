<script lang="ts">
  // As parcelas do contrato: as gravadas (ativo em diante) ou a prévia do que a ativação vai gerar
  // (rascunho). Vencida = prevista com o vencimento antes de hoje (a cobrar; quem dá baixa é o
  // complemento Financeiro). Com o Financeiro ligado, a recebida (ou em parte) aparece como tal. As
  // canceladas ficam escondidas, a não ser que peça.
  import type { NovaParcela, Parcela } from '../../gerado/api';
  import { data as dataBr, hojeISO, moeda } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';

  let {
    parcelas,
    previa = false,
    recebidas = {},
  }: { parcelas: (Parcela | NovaParcela)[]; previa?: boolean; recebidas?: Record<number, string> } = $props();

  let canceladas = $state(false);
  const hoje = hojeISO();
  const status = (p: Parcela | NovaParcela) => ('status' in p ? p.status : 'prevista');
  const visiveis = $derived(parcelas.filter((p) => canceladas || status(p) !== 'cancelada'));
  const quantasCanceladas = $derived(parcelas.filter((p) => status(p) === 'cancelada').length);

  const MESES = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez'];
  /** "nov/2026" a partir de "2026-11-01". */
  function mes(c: string | null) {
    return c ? `${MESES[Number(c.slice(5, 7)) - 1]}/${c.slice(0, 4)}` : '';
  }
</script>

<div class="overflow-x-auto">
  <table class="tabela">
    <thead><tr><th>Parcela</th><th class="w-28">Competência</th><th class="w-28">Vencimento</th><th class="w-32 text-right">Valor</th><th class="w-28">Situação</th></tr></thead>
    <tbody>
      {#each visiveis as p, i (i)}
        {@const s = status(p)}
        {@const vencida = s === 'prevista' && !!p.vencimento && p.vencimento < hoje}
        <tr class={s === 'cancelada' ? 'text-texto-3 line-through' : ''}>
          <td>{p.descricao}{#if 'origem' in p && p.origem !== 'contrato'}<span class="ml-1 text-[11px] text-texto-3">({p.origem === 'aditivo' ? 'aditivo' : 'renovação'})</span>{/if}</td>
          <td class="text-[12px]">{mes(p.competencia)}</td>
          <td class="text-[12px] whitespace-nowrap {vencida ? 'text-alerta' : ''}">{p.vencimento ? dataBr(p.vencimento) : 'sem data'}</td>
          <td class="num text-right">{moeda(p.valor)}</td>
          <td>
            {#if previa}<Badge texto="vai gerar" tom="cinza" />
            {:else if 'id' in p && recebidas[p.id] === 'pago'}<Badge texto="recebida" tom="verde" />
            {:else if 'id' in p && recebidas[p.id] === 'parcial'}<Badge texto="recebida em parte" tom="cinza" />
            {:else if s === 'cancelada'}<Badge texto="cancelada" tom="cinza" />
            {:else if vencida}<Badge texto="a cobrar" tom="amarelo" />
            {:else}<Badge texto="prevista" tom="azul" />{/if}
          </td>
        </tr>
      {:else}
        <tr><td colspan="5" class="py-4 text-center text-[13px] text-texto-3">{previa ? 'Preencha o pagamento para ver as parcelas.' : 'Nenhuma parcela.'}</td></tr>
      {/each}
    </tbody>
  </table>
</div>
{#if quantasCanceladas}
  <label class="flex items-center gap-1 px-4 py-2 text-[12px] text-texto-2"><input type="checkbox" bind:checked={canceladas} /> mostrar as {quantasCanceladas} canceladas</label>
{/if}
