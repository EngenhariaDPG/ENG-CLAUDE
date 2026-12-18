<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { StatusBasesPublicas } from '$lib/tipos';
  import { dataHora, inteiro, tamanho } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import BarraProgresso from '$lib/ui/BarraProgresso.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  let s = $state<StatusBasesPublicas | null>(null);
  let escolhidas = $state<string[]>([]);
  let naoPrev = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let estavaAtivo = false;

  async function carregar() {
    clearTimeout(timer);
    try {
      s = await chamar('bases_status');
      if (estavaAtivo && !s.tarefa.ativo) {
        if (s.tarefa.erro) toast.erro(s.tarefa.erro);
        else toast.ok(s.tarefa.resultado ?? 'Bases importadas');
        escolhidas = [];
      }
      estavaAtivo = s.tarefa.ativo;
      if (s.tarefa.ativo) timer = setTimeout(carregar, 1000);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  onDestroy(() => clearTimeout(timer));

  function alternar(f: string) {
    escolhidas = escolhidas.includes(f) ? escolhidas.filter((x) => x !== f) : [...escolhidas, f];
  }
  async function importar() {
    const r = await executar('bases_importar', { fontes: escolhidas, nao_previdenciaria: naoPrev });
    if (r) {
      s = r;
      estavaAtivo = true;
      carregar();
    }
  }
  async function cancelar() {
    await executar('bases_cancelar', {});
  }
  const download = $derived(
    (s?.bases ?? []).filter((b) => escolhidas.includes(b.fonte)).reduce((t, b) => t + b.download_bytes, 0) +
      (naoPrev && escolhidas.includes('pgfn') ? 1_440_000_000 : 0),
  );
</script>

<section class="card mb-4" id="bases">
  <div class="card-titulo">Bases públicas <span class="font-normal text-texto-3">cruzadas pelo CNPJ no Raio-X</span></div>
  {#if !s}
    <Carregando />
  {:else}
    <div class="space-y-3 p-4 t-texto">
      <p class="t-legenda text-texto-2">
        Dados abertos do governo baixados para o seu banco, como a base da Receita. Depois de importadas, o Raio-X de cada empresa consulta estas bases na hora, sem internet.
        Licitações (PNCP), BNDES, Diário de Justiça e CNES são consultados direto na internet a cada Raio-X e não precisam de importação.
      </p>
      <div class="divide-y divide-borda rounded-[2px] border border-borda">
        {#each s.bases as b (b.fonte)}
          <label class="flex cursor-pointer items-start gap-3 px-3 py-2 hover:bg-superficie-2">
            <input type="checkbox" class="mt-1" checked={escolhidas.includes(b.fonte)} onchange={() => alternar(b.fonte)} disabled={s.tarefa.ativo} />
            <div class="min-w-0 flex-1">
              <div class="flex flex-wrap items-center gap-2 font-medium">
                {b.nome}
                {#if b.importado_em}<Badge texto={`${inteiro(b.registros)} registros`} tom="verde" />{:else}<Badge texto="não importada" tom="cinza" />{/if}
              </div>
              <div class="t-legenda text-texto-2">{b.descricao}</div>
              <div class="t-legenda text-texto-3">
                Download de cerca de {tamanho(b.download_bytes)}{#if b.importado_em} · importada em {dataHora(b.importado_em)}{b.referencia ? ` (${b.referencia})` : ''}{/if}
              </div>
              <!-- [F27-R05] a última importação que falhou (mais nova que a que deu certo) -->
              {#if b.falha && b.falhou_em && (!b.importado_em || b.falhou_em > b.importado_em)}
                <div class="t-legenda text-perigo" data-falha-base={b.fonte}>A importação de {dataHora(b.falhou_em)} falhou: {b.falha}</div>
              {/if}
            </div>
          </label>
        {/each}
      </div>
      {#if escolhidas.includes('pgfn')}
        <div class="space-y-1 t-legenda">
          <label class="flex items-center gap-2"><input type="checkbox" bind:checked={naoPrev} disabled={s.tarefa.ativo} /> Incluir a dívida não previdenciária (mais 1,4 GB de download)</label>
          <div class="text-texto-3">
            {s.ufs.length ? `Só as empresas de ${s.ufs.join(', ')} (as UFs da sua base da Receita).` : 'Sem base da Receita importada: entram as empresas do país todo.'} Pessoa física fica de fora.
          </div>
        </div>
      {/if}
      {#if s.tarefa.ativo}
        <BarraProgresso p={s.tarefa} oncancelar={cancelar} />
      {:else if s.tarefa.erro}
        <div class="rounded-[2px] border border-perigo/25 bg-perigo-suave px-3 py-2 t-legenda text-perigo">Última importação: {s.tarefa.erro}</div>
      {/if}
      <div class="flex items-center justify-end gap-3">
        {#if escolhidas.length}<span class="t-legenda text-texto-3">Download de cerca de {tamanho(download)}</span>{/if}
        <button class="btn btn-primario" disabled={!escolhidas.length || s.tarefa.ativo} onclick={importar}>Importar ou atualizar</button>
      </div>
    </div>
  {/if}
</section>
