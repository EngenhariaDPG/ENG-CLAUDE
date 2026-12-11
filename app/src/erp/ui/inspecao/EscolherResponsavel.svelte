<script lang="ts">
  // Quem resolve a pendência (fase 18, F18-R01): o dono do equipamento (pelo nome, "JF Locações") ou a obra. Dois
  // botões grandes, para o dedo no celular; o mesmo no Eng ERP. Começa com o padrão da pergunta no modelo (F18-R02).
  import type { Responsavel } from '../../gerado/api';
  import { nomeDoResponsavel } from './formato';

  let { valor = $bindable(), dono }: {
    valor: Responsavel | null | undefined;
    /** o nome do dono do equipamento (o cliente) */
    dono: string;
  } = $props();
  const atual = $derived(valor ?? 'dono');
</script>

<div class="flex flex-wrap items-center gap-2" data-responsavel={atual}>
  <span class="t-legenda text-texto-2">Quem resolve:</span>
  {#each (['dono', 'obra'] as Responsavel[]).map((v) => [v, nomeDoResponsavel(v, dono)]) as [v, rotulo] (v)}
    <button type="button" class="btn min-h-11" class:btn-primario={atual === v} aria-pressed={atual === v}
      onclick={() => (valor = v as Responsavel)} data-responsavel-opcao={v}>{rotulo}</button>
  {/each}
</div>
