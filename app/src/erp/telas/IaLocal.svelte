<script lang="ts">
  // IA local do Eng ERP. O motor e os modelos são os mesmos do Eng Comercial (código comum,
  // `eng_sistema::ia::PainelIa`), e o modelo que o Comercial já baixou pode ser usado sem baixar de
  // novo (ADR 0040). A IA só sugere: nenhuma tela do ERP depende dela.
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { StatusIa } from '../gerado/api';
  import { tamanho } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import BarraProgresso from '$lib/ui/BarraProgresso.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import ModelosDeOutros from '$lib/ui/ModelosDeOutros.svelte';

  let s = $state<StatusIa | null>(null);
  let modelo = $state('');
  let backend = $state('');
  let opcoes = $state({ aproveitar_outros: true, contexto: 8192, threads: 0 });
  let timer: ReturnType<typeof setTimeout> | undefined;
  let estavaAtivo = false;

  async function carregar() {
    clearTimeout(timer);
    try {
      s = await chamar('ia_status');
      if (!modelo) modelo = s.instalacao.modelo?.id ?? s.recomendacao.modelo;
      if (!backend) backend = s.config.backend ?? s.recomendacao.backend;
      opcoes = { aproveitar_outros: s.config.aproveitar_outros, contexto: s.config.contexto, threads: s.config.threads };
      if (estavaAtivo && !s.tarefa.ativo) {
        if (s.tarefa.erro) toast.erro(s.tarefa.erro);
        else if (s.tarefa.resultado) toast.ok(s.tarefa.resultado);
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
  async function usarDeOutro(id: string) {
    const r = await executar('ia_usar_de_outro', { modelo: id }, 'Pronto: o ERP usa o mesmo arquivo do outro programa');
    if (r) {
      s = r;
      modelo = id;
    }
  }
  async function salvarOpcoes() {
    const r = await executar('ia_configurar', { ...opcoes, contexto: Number(opcoes.contexto), threads: Number(opcoes.threads) }, 'Opções da IA salvas');
    if (r) s = r;
  }
  const mudouEscolha = $derived(!!s && (s.instalacao.modelo?.id !== modelo || (s.config.backend ?? 'cpu') !== backend));
</script>

<section class="card" id="ia">
  <div class="card-titulo">
    IA local
    {#if s}{#if s.instalacao.instalado}<Badge texto={s.ligado ? 'ligada agora' : 'instalada'} tom="verde" />{:else}<Badge texto="não instalada" tom="amarelo" />{/if}{/if}
  </div>
  {#if !s}
    <Carregando />
  {:else}
    <div class="space-y-4 p-4 text-[13px]">
      <p class="text-[12px] text-texto-2">A IA só sugere (composição do orçamento, texto da proposta e do relatório). Tudo funciona à mão sem ela.</p>
      {#if s.instalacao.instalado}
        <div class="rounded-[2px] border border-ok/25 bg-ok-suave px-3 py-2">
          Em uso: <b>{s.instalacao.modelo?.nome}</b> ({s.instalacao.backend === 'cpu' ? 'processador' : s.instalacao.backend?.toUpperCase()}){#if s.instalacao.modelo_de} — o mesmo arquivo do <b>{s.instalacao.modelo_de}</b>, sem cópia{/if}.
        </div>
      {/if}
      {#if !s.instalacao.instalado && !s.tarefa.ativo && s.instalacao.modelo}
        <div class="rounded-[2px] border border-alerta/25 bg-alerta-suave px-3 py-2 text-alerta">
          {s.instalacao.problema}.{#if s.instalacao.modelo_de} O modelo já está no computador (do {s.instalacao.modelo_de}): “Instalar” baixa só o que falta.{/if}
        </div>
      {/if}
      {#if s.tarefa.ativo}
        <BarraProgresso p={s.tarefa} oncancelar={() => executar('ia_cancelar', {})} />
      {:else if s.tarefa.erro}
        <div class="rounded-[2px] border border-perigo/25 bg-perigo-suave px-3 py-2 text-[12px] text-perigo">Última tentativa: {s.tarefa.erro}</div>
      {/if}

      <ModelosDeOutros lista={s.de_outros} atual={s.instalacao.modelo?.id ?? null} ocupado={s.tarefa.ativo} onusar={usarDeOutro} />

      <div class="grid gap-3 sm:grid-cols-2">
        <div>
          <div class="rotulo">Este computador</div>
          <div>{s.hardware.ram_gb} GB de RAM · {s.hardware.nucleos} núcleos</div>
          {#each s.hardware.gpus as g (g.nome)}<div class="text-texto-2">{g.nome}</div>{/each}
        </div>
        <div>
          <div class="rotulo">Recomendação</div>
          <div>{s.modelos.find((m) => m.id === s?.recomendacao.modelo)?.nome}</div>
          <div class="text-[12px] text-texto-2">{s.recomendacao.motivo}</div>
        </div>
      </div>

      <div class="flex flex-wrap items-end gap-3">
        <Campo rotulo="Modelo" classe="w-96">
          <select class="input w-full" bind:value={modelo} disabled={s.tarefa.ativo}>
            {#each s.modelos as m (m.id)}<option value={m.id}>{m.nome} · {tamanho(m.tamanho_bytes)}{m.id === s.recomendacao.modelo ? ' (recomendado)' : ''}</option>{/each}
          </select>
        </Campo>
        <Campo rotulo="Onde roda" classe="w-80">
          <select class="input w-full" bind:value={backend} disabled={s.tarefa.ativo}>
            <option value="cpu">Processador (funciona sempre)</option>
            <option value="cuda">Placa NVIDIA (CUDA)</option>
            <option value="vulkan">Placa AMD/Intel/NVIDIA (Vulkan)</option>
          </select>
        </Campo>
        <button class="btn btn-primario" disabled={s.tarefa.ativo || (s.instalacao.instalado && !mudouEscolha)} onclick={instalar}>
          {s.instalacao.instalado ? 'Trocar para este' : 'Instalar'}
        </button>
        {#if s.ligado}<button class="btn btn-fantasma" onclick={async () => { const r = await executar('ia_desligar', {}); if (r) s = r; }}>Desligar agora</button>{/if}
      </div>

      <form class="grade-form border-t border-borda pt-3" onsubmit={(e) => { e.preventDefault(); salvarOpcoes(); }}>
        <label class="inteiro flex items-center gap-2"><input type="checkbox" bind:checked={opcoes.aproveitar_outros} /> Aproveitar o modelo e o motor que o Eng CRM já baixou (não baixa de novo)</label>
        <Campo rotulo="Contexto (tokens)" dica="Quanto texto a IA lê de uma vez"><input class="input" type="number" min="1024" step="1024" bind:value={opcoes.contexto} /></Campo>
        <Campo rotulo="Núcleos usados" dica="0 = automático"><input class="input" type="number" min="0" bind:value={opcoes.threads} /></Campo>
        <div class="inteiro flex justify-end"><button class="btn">Salvar opções</button></div>
      </form>
    </div>
  {/if}
</section>
