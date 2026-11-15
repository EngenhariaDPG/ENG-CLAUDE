<script lang="ts">
  // Os modelos de IA que o outro produto (Eng Comercial ou Eng ERP) já baixou neste computador, com o
  // botão para usar o mesmo arquivo sem baixar de novo (ADR 0040). Comum às telas de IA dos dois.
  import type { ModeloDeOutro } from '$lib/gerado/api';
  import { tamanho } from '$lib/formato';

  let {
    lista,
    atual = null,
    ocupado = false,
    onusar,
  }: {
    lista: ModeloDeOutro[];
    /** id do modelo em uso agora */
    atual?: string | null;
    /** instalação em andamento (os botões ficam desligados) */
    ocupado?: boolean;
    onusar: (id: string) => void;
  } = $props();
</script>

{#if lista.length}
  <div class="rounded-[2px] border border-acento/25 bg-acento-suave/40 p-3 text-[13px]">
    <div class="mb-1 font-medium">Já baixados por outro programa do Eng</div>
    <p class="mb-2 text-[12px] text-texto-2">
      Use o mesmo arquivo: nada é baixado nem copiado, e os vários GB ficam uma vez só no disco.
    </p>
    <div class="divide-y divide-borda rounded-[2px] border border-borda bg-superficie">
      {#each lista as o (o.modelo.id + o.caminho)}
        <div class="flex items-center justify-between gap-3 px-3 py-2">
          <div class="min-w-0">
            <div class="truncate font-medium" title={o.caminho}>{o.modelo.nome}</div>
            <div class="text-[12px] text-texto-3">baixado pelo {o.produto} · {tamanho(o.modelo.tamanho_bytes)}</div>
          </div>
          {#if atual === o.modelo.id}
            <span class="shrink-0 text-[12px] text-ok">em uso</span>
          {:else}
            <button class="btn btn-sm shrink-0" disabled={ocupado} onclick={() => onusar(o.modelo.id)}>Usar este</button>
          {/if}
        </div>
      {/each}
    </div>
  </div>
{/if}
