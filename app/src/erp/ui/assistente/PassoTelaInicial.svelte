<script lang="ts">
  // Passo "Tela inicial" do assistente da primeira abertura (F7-R05): o que o ERP abre todo dia (a
  // mesma escolha de Configurações → Tela inicial, guardada neste computador).
  import { escolherTelaInicial, telaInicial, TELAS_INICIAIS, type TelaInicial } from '../../recentes';

  let escolha = $state<TelaInicial>(telaInicial());

  /** Guarda a escolha. */
  export async function salvar(): Promise<boolean> {
    escolherTelaInicial(escolha);
    return true;
  }
</script>

<div class="space-y-2" role="radiogroup" aria-label="Tela inicial">
  {#each TELAS_INICIAIS as [k, rotulo] (k)}
    <label class="flex cursor-pointer items-center gap-3 rounded-[2px] border px-4 py-2.5 t-texto {escolha === k ? 'border-acento bg-acento-suave' : 'border-borda hover:bg-superficie-2'}">
      <input type="radio" name="tela-inicial" value={k} bind:group={escolha} />{rotulo}
    </label>
  {/each}
</div>
