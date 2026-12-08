<script lang="ts">
  // A correção da inspeção no celular (fase 15, F15-R05): a mesma tela da inspeção, começando pelas respostas dela.
  // A da fila muda à vontade (a data também); a que já foi para o ERP mantém a data e vira a mudança
  // `inspecao_corrigida`, que o Denys aceita em "Vindos do celular" (o PDF ganha a revisão nova).
  import type { ComecoInspecao, NovaInspecao } from '../erp/gerado/api';
  import FazerInspecao, { type Correcao } from '../erp/ui/inspecao/FazerInspecao.svelte';
  import { listarInspecoes } from './inspecoes';
  import { campo, equipamento, salvarCorrecao, servicoDoCampo } from './nucleo.svelte';
  import { voltar } from './navegacao.svelte';

  let { uuid }: { uuid: string } = $props();

  // a inspeção e o equipamento de quando a tela abriu (a correção não acompanha a sincronia no meio)
  const i = listarInspecoes(campo.dados, campo.fila, campo.mudancas).find((x) => x.uuid === uuid);
  const e = i ? equipamento(i.equipamento_id) : undefined;

  /** O começo da tela: o equipamento, as pendências que a inspeção da fila respondeu e o modelo dela. */
  function comeco(): ComecoInspecao | null {
    if (!i || !e) return null;
    const m = campo.dados?.modelos?.find((x) => x.id === i.nova.modelo_id);
    return {
      equipamento: e.resumo,
      checklist: [],
      // a correção da do ERP não mexe nas respostas às pendências de antes
      pendencias: i.origem === 'fila' ? e.pendencias : [],
      modelo: m ? { id: m.id, nome: m.dados.nome, assinaturas: m.dados.assinaturas } : null,
    };
  }
  const c = comeco();
  const correcao: Correcao | null = c && i
    ? { nova: i.nova, comeco: c, dataFixa: i.origem === 'erp', salvar: (nova: NovaInspecao) => salvarCorrecao(i, nova) }
    : null;
</script>

{#if correcao && i}
  <FazerInspecao equipamento={i.equipamento_id} servico={servicoDoCampo} {correcao} onconcluida={voltar} />
{:else}
  <p class="t-legenda text-texto-3">A inspeção ou o equipamento não está mais no celular: sincronize e tente de novo.</p>
{/if}
