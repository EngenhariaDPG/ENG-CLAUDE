<script lang="ts">
  // A barra de etapas da ficha (F3-R02, ADR 0049): as situações do caminho normal em ordem, as já
  // passadas marcadas, a atual em destaque; uma situação final fora do caminho (recusado,
  // cancelado) aparece no fim. Serve aos dois programas: quem usa passa as etapas (ex.:
  // `erp/etapas.ts`). Com `onescolher` (2.43, a oportunidade do CRM), cada etapa vira um botão que
  // muda a situação para ela; sem ele, a barra só mostra.
  type Etapa = { id: string; rotulo: string };
  let { etapas, atual, fora, onescolher }: {
    etapas: Etapa[];
    atual: string;
    fora?: { rotulo: string; tom: 'vermelho' | 'cinza' };
    onescolher?: (id: string) => void;
  } = $props();
  const classe = (agora: boolean, feita: boolean) =>
    `rounded-full border px-2.5 py-0.5 whitespace-nowrap ${agora ? 'border-acento bg-acento-suave font-semibold text-acento' : feita ? 'border-ok/30 bg-ok-suave text-ok' : 'border-borda text-texto-3'}`;
  const pos = $derived(etapas.findIndex((e) => e.id === atual));
</script>

<ol class="flex flex-wrap items-center gap-1 text-[12px]" aria-label="Etapas">
  {#each etapas as e, i (e.id)}
    {@const feita = i < pos}
    <!-- a etapa segue acesa quando a situação de fora não é final (pausado, substituído: cinza) -->
    {@const agora = i === pos && fora?.tom !== 'vermelho'}
    <li class="flex items-center gap-1" aria-current={agora ? 'step' : undefined}>
      {#if onescolher && !agora}
        <button type="button" class="{classe(agora, feita)} hover:border-acento hover:text-acento" title="Mudar para {e.rotulo}"
          onclick={() => onescolher(e.id)}>{feita ? '✓ ' : ''}{e.rotulo}</button>
      {:else}
        <span class={classe(agora, feita)}>{feita ? '✓ ' : ''}{e.rotulo}</span>
      {/if}
      {#if i < etapas.length - 1}<span class="text-texto-3" aria-hidden="true">›</span>{/if}
    </li>
  {/each}
  {#if fora}
    <li class="ml-1 flex items-center" aria-current={fora.tom === 'vermelho' ? 'step' : undefined}>
      <span class="rounded-full border px-2.5 py-0.5 font-semibold whitespace-nowrap
        {fora.tom === 'vermelho' ? 'border-perigo/40 bg-perigo-suave text-perigo' : 'border-borda bg-superficie-2 text-texto-2'}">{fora.rotulo}</span>
    </li>
  {/if}
</ol>
