<script lang="ts">
  // A janela do JF Obras: o topo com as quatro telas (Obras, Mapa, Rotas, Configurações), a situação da base e
  // "Atualizar a base"; a barra de andamento enquanto a atualização roda (baixar o cno.zip, ler as cidades, achar as
  // obras no mapa). A ficha da obra abre por cima de qualquer tela.
  // No celular (JF Obras para Android, tela estreita): as quatro telas viram abas fixas embaixo e a situação da base
  // desce para uma linha própria, abaixo do nome e dos botões.
  import BarraProgresso from '$lib/ui/BarraProgresso.svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import { dataHora } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import { chamar, tratarErro } from './api';
  import type { Obra } from './gerado/api';
  import { app, type Tela } from './estado.svelte';
  import FichaObra from './FichaObra.svelte';
  import { alternar } from './obras';
  import Obras from './telas/Obras.svelte';
  import Mapa from './telas/Mapa.svelte';
  import Rotas from './telas/Rotas.svelte';
  import Config from './telas/Config.svelte';

  const TELAS: { id: Tela; rotulo: string }[] = [
    { id: 'obras', rotulo: 'Obras' },
    { id: 'mapa', rotulo: 'Mapa' },
    { id: 'rotas', rotulo: 'Rotas' },
    { id: 'config', rotulo: 'Configurações' },
  ];

  let ficha = $state<Obra | null>(null);
  let rodava = false;

  /** Lê a situação da base; quando a atualização acaba, avisa e recarrega as telas. */
  async function lerEstado() {
    try {
      app.base = await chamar('obras_estado');
      const t = app.base.tarefa;
      if (rodava && !t.ativo) {
        if (t.erro) toast.erro(t.erro);
        else if (t.resultado) toast.ok(t.resultado);
        app.versao++;
      }
      rodava = t.ativo;
    } catch (e) {
      tratarErro(e);
    }
  }
  // as faixas de tamanho da configuração (a lista e o mapa usam)
  $effect(() => {
    chamar('config_ler').then((c) => (app.faixas = c.faixas)).catch(tratarErro);
  });
  // de segundo em segundo enquanto atualiza; de 15 em 15 parado
  $effect(() => {
    lerEstado();
    const id = setInterval(() => {
      if (rodava || Date.now() % 15000 < 1000) lerEstado();
    }, 1000);
    return () => clearInterval(id);
  });

  async function atualizar(soPontos = false) {
    try {
      await chamar('obras_atualizar', { so_pontos: soPontos });
      rodava = true;
      lerEstado();
    } catch (e) {
      tratarErro(e);
    }
  }

  function abrir(o: Obra) {
    ficha = o;
  }
</script>

<div class="flex min-h-screen flex-col bg-fundo text-texto">
  <header class="flex shrink-0 flex-wrap items-center gap-x-1 gap-y-1 border-b border-borda bg-superficie px-4 py-2 sm:h-12 sm:flex-nowrap sm:py-0">
    <img src="/icone-obras.png" alt="" width="20" height="20" class="mr-1" />
    <span class="mr-4 whitespace-nowrap font-semibold t-texto">JF Obras</span>
    <!-- no celular, as abas ficam presas embaixo (acima da barra do Android) -->
    <nav class="fixed inset-x-0 bottom-0 z-30 grid grid-cols-4 border-t border-borda bg-superficie sm:static sm:flex sm:gap-1 sm:border-0 sm:bg-transparent" aria-label="Telas">
      {#each TELAS as t (t.id)}
        <button class="px-1 py-3 t-texto sm:rounded-[2px] sm:px-3 sm:py-1.5 {app.tela === t.id ? 'bg-superficie-2 text-texto' : 'text-texto-2 hover:text-texto'}"
          aria-current={app.tela === t.id ? 'page' : undefined} onclick={() => (app.tela = t.id)} data-tela={t.id}>{t.rotulo}</button>
      {/each}
    </nav>
    <span class="order-last basis-full t-legenda text-texto-3 sm:order-none sm:ml-auto sm:basis-auto" data-situacao-base>
      {#if app.base}
        {app.base.obras.toLocaleString('pt-BR')} obras{app.base.aproximadas ? ` (${app.base.aproximadas} no centro da cidade)` : ''} ·
        {app.base.atualizado_em ? `atualizada em ${dataHora(app.base.atualizado_em)}` : 'base ainda não baixada'}
      {/if}
    </span>
    <div class="ml-auto flex items-center gap-3 sm:ml-3">
      {#if app.base?.por_procurar && !app.base.tarefa.ativo}
        <button class="btn btn-sm" onclick={() => atualizar(true)} title="Continua a procurar o endereço das obras que ainda não foram procuradas">Achar no mapa</button>
      {/if}
      <button class="btn btn-sm btn-primario" disabled={app.base?.tarefa.ativo} onclick={() => atualizar()} data-atualizar>Atualizar a base</button>
    </div>
  </header>
  {#if app.base?.tarefa.ativo}
    <div class="px-6 pt-3"><BarraProgresso p={app.base.tarefa} oncancelar={() => chamar('obras_parar').catch(tratarErro)} /></div>
  {/if}
  <main class="min-h-0 flex-1 pb-14 sm:pb-0">
    {#if app.tela === 'obras'}
      <Obras onabrir={abrir} />
    {:else if app.tela === 'mapa'}
      <Mapa onabrir={abrir} />
    {:else if app.tela === 'rotas'}
      <Rotas onabrir={abrir} />
    {:else}
      <Config />
    {/if}
  </main>
</div>

<FichaObra bind:obra={ficha} selecionada={!!ficha && app.selecionadas.includes(ficha.cno)}
  onmudou={() => app.versao++}
  onrota={(o) => (app.selecionadas = alternar(app.selecionadas, o.cno))}
  onmapa={(o) => { app.focar = o; app.tela = 'mapa'; }}
  onacertar={(o) => { app.acertando = o; app.tela = 'mapa'; }} />
<Toasts />
