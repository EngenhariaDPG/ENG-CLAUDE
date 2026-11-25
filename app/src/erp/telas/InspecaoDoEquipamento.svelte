<script lang="ts">
  // "Fazer a inspeção" no Eng ERP (fase 8, F8-R04 e F8-R05): a mesma tela do Eng Campo, com o serviço
  // do ERP (os comandos `inspecao_*`). No fim, volta à ficha do equipamento, na aba Inspeções.
  import { ir } from '$lib/rota.svelte';
  import FazerInspecao from '../ui/inspecao/FazerInspecao.svelte';
  import { servicoDoErp } from '../ui/inspecao/servico';

  let { id }: { id: number } = $props();
</script>

<div class="w-full px-4 py-5">
  <a class="t-legenda text-texto-3 hover:underline" href="#/equipamentos/{id}">‹ Voltar ao equipamento</a>
  <FazerInspecao equipamento={id} servico={servicoDoErp} onconcluida={() => ir(`/equipamentos/${id}`)} />
</div>
