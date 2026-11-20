<script lang="ts">
  // A chegada do "Abrir no Eng ERP" do Eng CRM (1.6, F5-R07, docs/acabamento/fase-5.md): acha o
  // cliente daqui ligado ao cliente `idEng` de lá e abre a ficha dele. Sem a ligação (o cliente ainda
  // não veio do CRM), explica e leva à lista.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import { ir } from '$lib/rota.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  let { idEng }: { idEng: number } = $props();
  let semLigacao = $state(false);

  onMount(async () => {
    try {
      const id = await chamar('integracao_cliente_do_crm', { id_eng: idEng });
      if (id) ir(`/clientes/${id}`);
      else semLigacao = true;
    } catch (e) {
      tratarErro(e);
      semLigacao = true;
    }
  });
</script>

<div class="w-full px-6 py-5">
  {#if semLigacao}
    <div class="card max-w-xl p-4 text-[13px]" data-sem-ligacao>
      <p>Este cliente do Eng CRM ainda não veio para o Eng ERP. Ele chega na próxima conversa entre os dois programas.</p>
      <a class="btn mt-3" href="#/clientes">Abrir a lista de clientes</a>
    </div>
  {:else}
    <Carregando />
  {/if}
</div>
