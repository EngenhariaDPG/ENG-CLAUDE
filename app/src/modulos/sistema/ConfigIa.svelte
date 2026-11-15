<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { ArquivoHf, ConfigIa, Modelo, RepoHf, StatusIa, TesteIa } from '$lib/tipos';
  import { tamanho } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import BarraProgresso from '$lib/ui/BarraProgresso.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import ModelosDeOutros from '$lib/ui/ModelosDeOutros.svelte';

  let s = $state<StatusIa | null>(null);
  let modelo = $state('');
  let backend = $state('');
  let cfg = $state<ConfigIa | null>(null);
  let avancado = $state(false);
  let testando = $state(false);
  let teste = $state<TesteIa | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let estavaAtivo = false;

  async function carregar() {
    clearTimeout(timer);
    try {
      s = await chamar('ia_status');
      if (!cfg) cfg = { ...s.config };
      if (!modelo) modelo = s.instalacao.modelo?.id ?? s.recomendacao.modelo;
      if (!backend) backend = s.config.backend ?? s.recomendacao.backend;
      if (estavaAtivo && !s.tarefa.ativo) {
        if (s.tarefa.erro) toast.erro(s.tarefa.erro);
        else if (s.tarefa.resultado) toast.ok(s.tarefa.resultado);
        cfg = { ...s.config };
      }
      estavaAtivo = s.tarefa.ativo;
      if (s.tarefa.ativo) timer = setTimeout(carregar, 1000);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  onDestroy(() => clearTimeout(timer));

  async function instalar() {
    if (await executar('ia_instalar', { modelo, backend })) {
      estavaAtivo = true;
      carregar();
    }
  }
  // o modelo que o Eng ERP já baixou: usa o mesmo arquivo, sem baixar de novo (ADR 0040)
  async function usarDeOutro(id: string) {
    const r = await executar('ia_usar_de_outro', { modelo: id }, 'Pronto: o Eng usa o mesmo arquivo do outro programa');
    if (r) {
      s = r;
      modelo = id;
    }
  }
  async function cancelar() {
    await executar('ia_cancelar', {});
  }
  async function testar() {
    testando = true;
    teste = null;
    try {
      teste = await chamar('ia_testar');
    } catch (e) {
      tratarErro(e);
    } finally {
      testando = false;
      carregar();
    }
  }
  async function salvar() {
    if (!cfg) return;
    const r = await executar('sistema_preferencias_salvar', {
      ia: { ...cfg, threads: Number(cfg.threads) || 0, contexto: Number(cfg.contexto) || 8192, url_externa: cfg.url_externa || null },
    }, 'Configuração da IA salva');
    if (r) carregar();
  }

  // ------------------------------------------------ Hugging Face
  let hfAberto = $state(false);
  let hfTexto = $state('');
  let hfBuscando = $state(false);
  let hfRepos = $state<RepoHf[] | null>(null);
  let hfRepo = $state('');
  let hfArquivos = $state<ArquivoHf[] | null>(null);
  let hfAdicionando = $state('');

  async function hfBuscar() {
    const t = hfTexto.trim();
    if (!t) return;
    hfBuscando = true;
    hfArquivos = null;
    try {
      // "dono/nome" vai direto para os arquivos do repositório
      if (/^[\w.-]+\/[\w.-]+$/.test(t)) {
        hfRepos = null;
        await hfVerArquivos(t);
      } else {
        hfRepos = await chamar('ia_hf_buscar', { texto: t });
      }
    } catch (e) {
      tratarErro(e);
    } finally {
      hfBuscando = false;
    }
  }
  async function hfVerArquivos(repo: string) {
    hfRepo = repo;
    hfArquivos = null;
    try {
      hfArquivos = await chamar('ia_hf_arquivos', { repo });
    } catch (e) {
      tratarErro(e);
    }
  }
  async function hfAdicionar(a: ArquivoHf) {
    hfAdicionando = a.arquivo;
    try {
      s = await chamar('ia_hf_adicionar', { repo: hfRepo, arquivo: a.arquivo });
      modelo = `hf:${hfRepo}/${a.arquivo}`;
      toast.ok('Modelo adicionado à lista. Clique em “Baixar e instalar” para usar.');
    } catch (e) {
      tratarErro(e);
    } finally {
      hfAdicionando = '';
    }
  }
  const vramGb = $derived(Math.max(0, ...(s?.hardware.gpus ?? []).map((g) => (g.vram_mb ?? 0) / 1024)));
  function cabe(memoria: number): { texto: string; tom: 'verde' | 'amarelo' | 'vermelho' } {
    if (!s) return { texto: '', tom: 'verde' };
    if (vramGb >= 2 && memoria <= vramGb) return { texto: 'cabe na placa de vídeo', tom: 'verde' };
    if (memoria <= s.hardware.ram_gb * 0.7) return { texto: vramGb >= 2 ? 'roda no processador (mais lento)' : 'roda no processador', tom: 'amarelo' };
    return { texto: 'memória insuficiente', tom: 'vermelho' };
  }
  const familias = $derived.by(() => {
    const g = new Map<string, Modelo[]>();
    for (const m of s?.modelos ?? []) g.set(m.familia, [...(g.get(m.familia) ?? []), m]);
    return [...g.entries()];
  });
  const mil = (n: number) => (n >= 1e6 ? `${(n / 1e6).toFixed(1)} mi` : n >= 1e3 ? `${Math.round(n / 1e3)} mil` : String(n));

  const recomendado = $derived(s?.recomendacao.modelo);
  const mudouEscolha = $derived(!!s && (s.instalacao.modelo?.id !== modelo || (s.config.backend ?? 'cpu') !== backend));
</script>

<section class="card mb-4" id="ia">
  <div class="card-titulo">
    IA local
    {#if s}
      {#if s.instalacao.instalado}<Badge texto={s.ligado ? 'ligada agora' : 'instalada'} tom="verde" />{:else}<Badge texto="não instalada" tom="amarelo" />{/if}
    {/if}
  </div>
  {#if !s}
    <Carregando />
  {:else}
    <div class="space-y-4 p-4">
      <div class="grid gap-3 text-[13px] sm:grid-cols-2">
        <div>
          <div class="rotulo">Este computador</div>
          <div>{s.hardware.ram_gb} GB de RAM · {s.hardware.nucleos} núcleos{s.hardware.avx2 ? '' : ' · sem AVX2'}</div>
          {#each s.hardware.gpus as g (g.nome)}<div class="text-texto-2">{g.nome}{g.vram_mb ? ` · ${Math.round(g.vram_mb / 1024)} GB` : ''}</div>{/each}
          {#if !s.hardware.gpus.length}<div class="text-texto-2">Sem placa de vídeo dedicada</div>{/if}
        </div>
        <div>
          <div class="rotulo">Recomendação</div>
          <div>{s.modelos.find((m) => m.id === s?.recomendacao.modelo)?.nome} · {s.recomendacao.backend === 'cpu' ? 'processador' : s.recomendacao.backend.toUpperCase()}</div>
          <div class="text-[12px] text-texto-2">{s.recomendacao.motivo}</div>
        </div>
      </div>

      {#if s.instalacao.instalado}
        <div class="rounded-[2px] border border-ok/25 bg-ok-suave px-3 py-2 text-[13px]">
          Instalado: {#if s.instalacao.externo}<b>servidor externo</b> ({s.config.url_externa}).{:else}<b>{s.instalacao.modelo?.nome}</b> ({s.instalacao.backend === 'cpu' ? 'processador' : s.instalacao.backend?.toUpperCase()}).{/if}{#if s.instalacao.modelo_de} O arquivo é o do {s.instalacao.modelo_de} (sem cópia).{/if} A IA liga sozinha quando a fila de campanhas precisa e desliga após alguns minutos parada.
        </div>
      {:else if !s.tarefa.ativo}
        <div class="rounded-[2px] border border-alerta/25 bg-alerta-suave px-3 py-2 text-[13px] text-alerta">
          {s.instalacao.problema}. Sem a IA, as campanhas ficam paradas na fila.
        </div>
      {/if}
      {#if s.aviso}
        <div class="rounded-[2px] border border-alerta/25 bg-alerta-suave px-3 py-2 text-[13px] text-alerta">{s.aviso}.</div>
      {/if}

      {#if s.tarefa.ativo}
        <BarraProgresso p={s.tarefa} oncancelar={cancelar} />
      {:else if s.tarefa.erro}
        <div class="rounded-[2px] border border-perigo/25 bg-perigo-suave px-3 py-2 text-[12px] text-perigo">Última tentativa: {s.tarefa.erro}</div>
      {/if}

      <ModelosDeOutros lista={s.de_outros} atual={s.instalacao.modelo?.id ?? null} ocupado={s.tarefa.ativo} onusar={usarDeOutro} />

      <div>
        <div class="rotulo">Modelo</div>
        <div class="space-y-3">
          {#each familias as [familia, lista] (familia)}
            <div>
              <div class="mb-1 text-[11px] uppercase tracking-wide text-texto-3">{familia}</div>
              <div class="grid gap-2 sm:grid-cols-3">
                {#each lista as m (m.id)}
                  {@const c = cabe(m.memoria_gb)}
                  <button type="button" class="rounded-[2px] border px-3 py-2 text-left text-[12px] transition-colors {modelo === m.id ? 'border-acento bg-acento-suave' : 'border-borda hover:border-acento/40'}"
                    onclick={() => (modelo = m.id)} disabled={s.tarefa.ativo}>
                    <div class="flex items-center justify-between gap-2 text-[13px] font-medium"><span class="truncate" title={m.nome}>{m.nome}</span>{#if m.id === recomendado}<Badge texto="recomendado" tom="azul" />{:else if m.id === s.instalacao.modelo?.id}<Badge texto="instalado" tom="verde" />{/if}</div>
                    <div class="text-texto-3">{tamanho(m.tamanho_bytes)} · {m.memoria_gb} GB de memória · <span class={c.tom === 'vermelho' ? 'text-perigo' : c.tom === 'amarelo' ? 'text-alerta' : 'text-ok'}>{c.texto}</span></div>
                    <div class="mt-1 text-texto-2">{m.descricao}</div>
                  </button>
                {/each}
              </div>
            </div>
          {/each}
        </div>
      </div>

      <div class="rounded-[2px] border border-borda">
        <button type="button" class="flex w-full items-center justify-between px-3 py-2 text-left text-[13px] font-medium" onclick={() => (hfAberto = !hfAberto)}>
          Procurar outro modelo no Hugging Face <span class="text-texto-3">{hfAberto ? '▴' : '▾'}</span>
        </button>
        {#if hfAberto}
          <div class="space-y-3 border-t border-borda p-3 text-[12px]">
            <p class="text-texto-2">Qualquer modelo de instrução em formato GGUF serve (Qwen, Gemma, Phi, Mistral, DeepSeek, Llama…). Digite o nome (ex.: <i>qwen3 8b</i>) ou o repositório (ex.: <i>bartowski/Qwen2.5-7B-Instruct-GGUF</i>). Prefira os arquivos Q4_K_M: bom equilíbrio entre tamanho e qualidade.</p>
            <form class="flex gap-2" onsubmit={(e) => { e.preventDefault(); hfBuscar(); }}>
              <input class="input flex-1" bind:value={hfTexto} placeholder="nome do modelo ou dono/repositório" />
              <button class="btn" disabled={hfBuscando || !hfTexto.trim()}>{hfBuscando ? 'Procurando…' : 'Procurar'}</button>
            </form>
            {#if hfRepos}
              {#if !hfRepos.length}
                <div class="text-texto-3">Nenhum repositório com GGUF achado.</div>
              {:else}
                <div class="max-h-64 divide-y divide-borda overflow-y-auto rounded-[2px] border border-borda">
                  {#each hfRepos as r (r.repo)}
                    <button type="button" class="flex w-full items-center justify-between gap-3 px-3 py-1.5 text-left hover:bg-superficie-2 {hfRepo === r.repo ? 'bg-acento-suave' : ''}" onclick={() => hfVerArquivos(r.repo)}>
                      <span class="truncate">{r.repo}{#if r.imagem}<span class="ml-1 text-texto-3">(texto e imagem; o Eng usa só o texto)</span>{/if}</span>
                      <span class="shrink-0 text-texto-3">{mil(r.downloads)} downloads{r.atualizado ? ` · ${r.atualizado}` : ''}</span>
                    </button>
                  {/each}
                </div>
              {/if}
            {/if}
            {#if hfRepo && hfArquivos}
              <div>
                <div class="mb-1 font-medium">{hfRepo}</div>
                {#if !hfArquivos.length}
                  <div class="text-texto-3">Este repositório não tem arquivo GGUF inteiro para instalar (só partes ou imagem).</div>
                {:else}
                  <div class="divide-y divide-borda rounded-[2px] border border-borda">
                    {#each hfArquivos as a (a.arquivo)}
                      {@const c = cabe(a.memoria_gb)}
                      {@const ja = s.modelos.some((m) => m.repo === hfRepo && m.arquivo === a.arquivo)}
                      <div class="flex items-center justify-between gap-3 px-3 py-1.5">
                        <div class="min-w-0">
                          <div class="truncate">{a.arquivo} {#if a.sugerido}<Badge texto="sugerido" tom="azul" />{/if}</div>
                          <div class="text-texto-3">{tamanho(a.tamanho_bytes)} · {a.memoria_gb} GB de memória · <span class={c.tom === 'vermelho' ? 'text-perigo' : c.tom === 'amarelo' ? 'text-alerta' : 'text-ok'}>{c.texto}</span></div>
                        </div>
                        <button class="btn shrink-0" disabled={ja || !!hfAdicionando || s.tarefa.ativo} onclick={() => hfAdicionar(a)}>{ja ? 'Na lista' : hfAdicionando === a.arquivo ? 'Conferindo…' : 'Adicionar'}</button>
                      </div>
                    {/each}
                  </div>
                {/if}
              </div>
            {:else if hfRepo && !hfRepos}
              <div class="text-texto-3">Carregando os arquivos…</div>
            {/if}
          </div>
        {/if}
      </div>
      <div class="flex flex-wrap items-end gap-3">
        <Campo rotulo="Onde roda">
          <select class="input w-72" bind:value={backend} disabled={s.tarefa.ativo}>
            <option value="cpu">Processador (funciona sempre)</option>
            <option value="cuda">Placa NVIDIA (CUDA)</option>
            <option value="vulkan">Placa AMD/Intel/NVIDIA (Vulkan)</option>
          </select>
        </Campo>
        <button class="btn btn-primario" disabled={s.tarefa.ativo || (s.instalacao.instalado && !mudouEscolha)} onclick={instalar}>
          {s.instalacao.instalado ? 'Trocar para este modelo' : 'Baixar e instalar'}
        </button>
        <button class="btn" disabled={!s.instalacao.instalado || testando || s.tarefa.ativo} onclick={testar}>{testando ? 'Testando…' : 'Testar velocidade'}</button>
        {#if s.ligado}<button class="btn btn-fantasma" onclick={async () => { await executar('ia_desligar', {}); carregar(); }}>Desligar agora</button>{/if}
      </div>
      {#if teste}
        <div class="rounded-[2px] border border-borda bg-superficie-2 px-3 py-2 text-[13px]">
          <div class="text-texto-2">“{teste.exemplo}”</div>
          <div class="mt-1 text-[12px]"><b>{teste.tokens_por_segundo}</b> tokens/s · {teste.segundos} s
            {#if teste.tokens_por_segundo < 4}<span class="text-alerta"> — lento; considere um modelo menor.</span>{/if}</div>
        </div>
      {/if}

      <button type="button" class="link text-[12px]" onclick={() => (avancado = !avancado)}>{avancado ? 'Esconder' : 'Mostrar'} opções avançadas</button>
      {#if avancado && cfg}
        <form class="grade-form" onsubmit={(e) => { e.preventDefault(); salvar(); }}>
          <Campo rotulo="Núcleos usados" dica="0 = automático"><input class="input" type="number" min="0" bind:value={cfg.threads} /></Campo>
          <Campo rotulo="Contexto (tokens)" dica="Quanto texto da pesquisa a IA lê de uma vez"><input class="input" type="number" min="2048" step="1024" bind:value={cfg.contexto} /></Campo>
          <Campo rotulo="Servidor externo (opcional)" dica="Ollama/LM Studio, ex.: http://127.0.0.1:11434 — substitui o llama.cpp do Eng"><input class="input" bind:value={cfg.url_externa} placeholder="vazio = IA do próprio Eng" /></Campo>
          <Campo rotulo="Modelo no servidor externo"><input class="input" bind:value={cfg.modelo_externo} placeholder="ex.: llama3.2:3b" /></Campo>
          <div class="inteiro flex justify-end"><button class="btn">Salvar opções</button></div>
        </form>
      {/if}
    </div>
  {/if}
</section>
