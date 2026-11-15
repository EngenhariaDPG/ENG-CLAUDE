<script lang="ts">
  // Um item da carteira: entrega, vencimento, recorrência, avaliação do cliente; voltar para
  // "entregue" e arquivar.
  import { chamar, executar } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { decimalParaInput, moeda, paraDecimal } from '$lib/formato';
  import type { ItemCarteira } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  let { item, onfechar, onmudou }: { item: ItemCarteira; onfechar: () => void; onmudou: () => void } = $props();

  let aberto = $state(true);
  $effect(() => {
    if (!aberto) onfechar();
  });
  // a cópia editável (o item não muda enquanto a janela está aberta)
  // svelte-ignore state_referenced_locally
  const i = item;
  let d = $state({
    descricao: i.descricao,
    recorrente: i.recorrente,
    valor_mensal: decimalParaInput(i.valor_mensal),
    validade_meses: i.validade_meses === null ? '' : String(i.validade_meses),
    entregue_em: i.entregue_em ?? '',
    vence_em: i.vence_em ?? '',
  });
  let nota = $state(i.avaliacao === null ? '' : String(i.avaliacao));
  let obs = $state(i.avaliacao_obs ?? '');
  let depoimento = $state(i.depoimento_autorizado);

  const form = new Formulario(async () => {
    await chamar('carteira_editar', {
      id: i.id,
      dados: {
        descricao: d.descricao,
        recorrente: d.recorrente,
        valor_mensal: paraDecimal(d.valor_mensal),
        validade_meses: d.validade_meses === '' ? null : Number(d.validade_meses),
        entregue_em: d.entregue_em || null,
        // vencimento só vai se você mudou (senão sai da entrega mais a validade)
        vence_em: d.vence_em && d.vence_em !== i.vence_em ? d.vence_em : null,
      },
    });
    if (nota !== '' && (Number(nota) !== i.avaliacao || obs !== (i.avaliacao_obs ?? '') || depoimento !== i.depoimento_autorizado)) {
      await chamar('carteira_avaliar', { id: i.id, nota: Number(nota), obs: obs || null, depoimento });
    }
    toast.ok('Item salvo');
    aberto = false;
    onmudou();
  });

  async function reabrir() {
    if (await executar('carteira_reabrir', { id: i.id }, 'Item voltou para "entregue"')) {
      aberto = false;
      onmudou();
    }
  }
  async function arquivar() {
    if (await executar('carteira_arquivar', { id: i.id }, 'Item arquivado')) {
      aberto = false;
      onmudou();
    }
  }
</script>

<FormModal bind:aberto titulo={`${i.empresa_nome} — ${i.oportunidade_codigo}`} {form}>
  <Campo rotulo="O que foi vendido" classe="inteiro" erro={form.de('descricao', 'Descreva o que foi vendido')}>
    <input class="input" bind:value={d.descricao} />
  </Campo>
  <Campo rotulo="Entregue em"><input class="input" type="date" bind:value={d.entregue_em} /></Campo>
  <Campo rotulo="Validade (meses)" dica="vazio: não vence" erro={form.de('validade_meses', 'De 1 a 120 meses')}>
    <input class="input" type="number" min="1" max="120" bind:value={d.validade_meses} />
  </Campo>
  <Campo rotulo="Vence em" dica="sai da entrega + validade; mude só se for outra data" erro={form.de('vence_em', 'Depois da entrega')}>
    <input class="input" type="date" bind:value={d.vence_em} />
  </Campo>
  <div class="flex flex-col gap-1">
    <label class="rotulo flex items-center gap-2"><input type="checkbox" bind:checked={d.recorrente} /> Contrato recorrente</label>
    {#if d.recorrente}<input class="input" bind:value={d.valor_mensal} placeholder="valor por mês (R$)" />{/if}
  </div>
  <div class="inteiro mt-1 border-t border-borda pt-3 text-[12px] text-texto-2">Vendido por {moeda(i.valor)}{i.servico_nome ? ` · ${i.servico_nome}` : ''}</div>
  <Campo rotulo="Nota do cliente (0 a 10)" erro={form.de('avaliacao', 'De 0 a 10')}>
    <input class="input" type="number" min="0" max="10" bind:value={nota} disabled={!d.entregue_em} />
  </Campo>
  <Campo rotulo="O que o cliente disse"><input class="input" bind:value={obs} disabled={!d.entregue_em} /></Campo>
  <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={depoimento} disabled={!d.entregue_em || !obs.trim()} /> O cliente autorizou usar o que disse como depoimento</label>
  {#snippet acoes()}
    {#if i.situacao === 'renovacao' || i.situacao === 'nao_renova'}<button class="btn btn-fantasma mr-auto" onclick={reabrir}>Voltar para "entregue"</button>{/if}
    <button class="btn btn-fantasma {i.situacao === 'renovacao' || i.situacao === 'nao_renova' ? '' : 'mr-auto'}" onclick={arquivar}>Arquivar</button>
  {/snippet}
</FormModal>
