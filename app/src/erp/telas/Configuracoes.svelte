<script lang="ts">
  // Configurações do Eng ERP 0.1: a IA local e o backup. (Os dados da empresa têm tela própria, em
  // Cadastros.)
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { Backups } from '../gerado/api';
  import { data as dataBr, tamanho } from '$lib/formato';
  import Carregando from '$lib/ui/Carregando.svelte';
  import IaLocal from './IaLocal.svelte';

  let b = $state<Backups | null>(null);
  let fazendo = $state(false);
  onMount(async () => {
    try {
      b = await chamar('backup_listar');
    } catch (e) {
      tratarErro(e);
    }
  });
  async function fazer() {
    fazendo = true;
    const r = await executar('backup_fazer', {}, 'Backup feito');
    if (r) b = r;
    fazendo = false;
  }
</script>

<div class="mx-auto max-w-4xl space-y-4 p-5">
  <h1 class="text-lg font-semibold">Configurações</h1>
  <IaLocal />
  <section class="card" id="backup">
    <div class="card-titulo">Backup</div>
    {#if !b}
      <Carregando />
    {:else}
      <div class="space-y-3 p-4 text-[13px]">
        <p class="text-[12px] text-texto-2">
          {b.automatico ? 'O backup automático roda uma vez por dia com o programa aberto.' : 'O backup automático está desligado.'}
          Os arquivos ficam em <span class="font-mono">{b.pasta}</span>.
        </p>
        <button class="btn" disabled={fazendo} onclick={fazer}>{fazendo ? 'Fazendo o backup…' : 'Fazer backup agora'}</button>
        {#if b.arquivos.length}
          <table class="tabela">
            <thead><tr><th>Dia</th><th>Arquivo</th><th class="text-right">Tamanho</th></tr></thead>
            <tbody>
              {#each b.arquivos.slice(0, 10) as a (a.caminho)}
                <tr><td class="whitespace-nowrap">{dataBr(a.data ?? null)}</td><td class="font-mono text-[12px]">{a.nome}</td><td class="text-right">{tamanho(a.bytes)}</td></tr>
              {/each}
            </tbody>
          </table>
        {/if}
      </div>
    {/if}
  </section>
</div>
