<script lang="ts">
  // Configurações → Tela inicial (2.43, F4-R03): o que abre primeiro neste computador. Igual à página
  // do ERP; vale da próxima vez que o programa abrir.
  import { toast } from '$lib/toast.svelte';
  import { escolherTelaInicialCrm, telaInicialCrm, TELAS_INICIAIS_CRM, type TelaInicialCrm } from '../painel/inicio';

  let inicio = $state<TelaInicialCrm>(telaInicialCrm());
  function trocar(t: TelaInicialCrm) {
    inicio = t;
    escolherTelaInicialCrm(t);
    toast.ok('Tela inicial guardada: vale da próxima vez que abrir o Eng CRM');
  }
</script>

<section class="card" id="inicio">
  <div class="card-titulo">Tela inicial <span class="font-normal text-texto-3">o que abre primeiro neste computador</span></div>
  <div class="space-y-2 p-4 text-[13px]">
    {#each TELAS_INICIAIS_CRM as [t, rotulo] (t)}
      <label class="flex items-center gap-2"><input type="radio" name="inicio" checked={inicio === t} onchange={() => trocar(t)} /> {rotulo}</label>
    {/each}
    <p class="pt-1 text-[12px] text-texto-3">Se a última oportunidade foi arquivada, abre o Funil. Quando a primeira tela não é o Hoje, o sininho no alto mostra o que precisa de você.</p>
  </div>
</section>
