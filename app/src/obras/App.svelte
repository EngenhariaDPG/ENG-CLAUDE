<script lang="ts">
  // A janela do JF Obras: o topo com as quatro telas (Obras, Mapa, Rotas, Configurações), a situação da base e
  // "Atualizar a base"; a barra de andamento enquanto a atualização roda (baixar o cno.zip, ler as cidades, achar as
  // obras no mapa). A ficha da obra abre por cima de qualquer tela.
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
  <header class="flex h-12 shrink-0 items-center gap-1 border-b border-borda bg-superficie px-4">
    <img src="/icone-obras.png" alt="" width="20" height="20" class="mr-1" />
    <span class="mr-4 font-semibold t-texto">JF Obras</span>
    <nav class="flex gap-1" aria-label="Telas">
      {#each TELAS as t (t.id)}
        <button class="rounded-[2px] px-3 py-1.5 t-texto {app.tela === t.id ? 'bg-superficie-2 text-texto' : 'text-texto-2 hover:text-texto'}"
          aria-current={app.tela === t.id ? 'page' : undefined} onclick={() => (app.tela = t.id)} data-tela={t.id}>{t.rotulo}</button>
      {/each}
    </nav>
    <div class="ml-auto flex items-center gap-3">
      <span class="t-legenda text-texto-3" data-situacao-base>
        {#if app.base}
          {app.base.obras.toLocaleString('pt-BR')} obras{app.base.aproximadas ? ` (${app.base.aproximadas} no centro da cidade)` : ''} ·
          {app.base.atualizado_em ? `atualizada em ${dataHora(app.base.atualizado_em)}` : 'base ainda não baixada'}
        {/if}
      </span>
      {#if app.base?.por_procurar && !app.base.tarefa.ativo}
        <button class="btn btn-sm" onclick={() => atualizar(true)} title="Continua a procurar o endereço das obras que ainda não foram procuradas">Achar no mapa</button>
      {/if}
      <button class="btn btn-sm btn-primario" disabled={app.base?.tarefa.ativo} onclick={() => atualizar()} data-atualizar>Atualizar a base</button>
    </div>
  </header>
  {#if app.base?.tarefa.ativo}
    <div class="px-6 pt-3"><BarraProgresso p={app.base.tarefa} oncancelar={() => chamar('obras_parar').catch(tratarErro)} /></div>
  {/if}
  <main class="min-h-0 flex-1">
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
