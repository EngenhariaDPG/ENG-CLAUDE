<script lang="ts">
  // O aviso de repetido do cadastro novo (F3-R05): os cadastros com o mesmo nome ou CNPJ/CPF, cada
  // um com o botão que abre o que já existe. Só avisa; não impede salvar. `onabrir` fecha a janela
  // de criar antes de ir para o cadastro que já existe (F6-R04).
  import type { Parecido } from '../../gerado/api';

  let { parecidos, onabrir }: { parecidos: Parecido[]; onabrir?: () => void } = $props();
</script>

{#if parecidos.length}
  <div class="inteiro rounded-[2px] border border-alerta/25 bg-alerta-suave px-3 py-2 t-legenda" data-parecidos>
    <div class="font-medium text-alerta">Já existe um cadastro parecido. Confira antes de criar outro:</div>
    {#each parecidos as x (x.id)}
      <div class="mt-1 flex items-center gap-2">
        <span>{x.nome}{x.cidade ? ` · ${x.cidade}` : ''} <span class="text-texto-3">({x.motivo === 'documento' ? 'mesmo CNPJ/CPF' : 'mesmo nome'})</span></span>
        <a class="btn btn-sm ml-auto" href={`#/clientes/${x.id}`} onclick={() => onabrir?.()}>Abrir o que já existe</a>
      </div>
    {/each}
  </div>
{/if}
