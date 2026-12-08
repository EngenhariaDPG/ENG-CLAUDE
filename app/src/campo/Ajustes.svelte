<script lang="ts">
  // Os ajustes do Eng Campo (fase 15, F15-R01): o pareamento com o Eng ERP, os dados da empresa que vão no relatório
  // e a versão do aplicativo.
  import { onMount } from 'svelte';
  import { dataHora } from '$lib/formato';
  import { noAparelho } from './nativo';
  import { campo } from './nucleo.svelte';
  import { ir } from './navegacao.svelte';

  let versao = $state('');
  onMount(async () => {
    if (!noAparelho) return void (versao = 'no navegador');
    try {
      const { getVersion } = await import('@tauri-apps/api/app');
      versao = await getVersion();
    } catch {
      versao = '';
    }
  });
  const d = $derived(campo.dados);
</script>

<section class="space-y-3" data-ajustes>
  <h1 class="t-pagina font-semibold">Ajustes</h1>
  <div class="t-cartao space-y-2" data-ajustes-pareamento>
    <h2 class="font-semibold">Eng ERP</h2>
    {#if campo.pareamento}
      <p class="t-texto">Pareado com <span class="font-mono t-legenda">{campo.pareamento.url}</span></p>
      {#if d?.gerado_em}<p class="t-legenda text-texto-3">Dados do ERP de {dataHora(d.gerado_em)}</p>{/if}
    {:else if d}
      <p class="t-texto">Sem o computador: tudo fica no celular até parear.</p>
    {:else}
      <p class="t-texto">Ainda não pareado.</p>
    {/if}
    <button class="btn min-h-11 w-full justify-center" onclick={() => ir({ nome: 'parear' })} data-abrir-parear>
      {campo.pareamento ? 'Parear de novo' : 'Parear com o Eng ERP'}</button>
  </div>
  {#if d}
    <dl class="t-cartao grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 t-texto">
      <dt class="text-texto-3">Empresa</dt><dd>{d.empresa || '—'}</dd>
      <dt class="text-texto-3">Responsável técnico</dt><dd>{d.rt_nome ?? '—'}</dd>
      <dt class="text-texto-3">CREA</dt><dd>{d.rt_crea ?? '—'}</dd>
    </dl>
    <p class="t-legenda text-texto-3">A empresa e o RT saem no relatório em PDF. Depois de parear, vêm do Eng ERP.</p>
  {/if}
  {#if versao}<p class="t-legenda text-texto-3" data-versao>Eng Campo {versao}</p>{/if}
</section>
