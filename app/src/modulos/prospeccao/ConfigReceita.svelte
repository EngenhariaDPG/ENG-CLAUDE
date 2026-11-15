<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { ConfigReceita, Previa, StatusReceita } from '$lib/tipos';
  import { dataHora, inteiro, tamanho, UFS } from '$lib/formato';
  import BarraProgresso from '$lib/ui/BarraProgresso.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';

  let { compacto = false, onimportado }: { compacto?: boolean; onimportado?: () => void } = $props();

  let s = $state<StatusReceita | null>(null);
  let cfg = $state<ConfigReceita | null>(null);
  let escolhidas = $state<string[]>([]);
  let previa = $state<Previa | null>(null);
  let calculando = $state(false);
  let avancado = $state(false);
  let remover = $state<string | null>(null);
  let confirmarAberto = $state(false);
  let removendo = $state<string | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let estavaAtivo = false;

  async function carregar() {
    clearTimeout(timer);
    try {
      s = await chamar('receita_status');
      if (!cfg) cfg = { ...s.config };
      if (estavaAtivo && !s.tarefa.ativo) {
        if (s.tarefa.erro) toast.erro(s.tarefa.erro);
        else {
          toast.ok(s.tarefa.resultado ?? 'Importação concluída');
          escolhidas = [];
          previa = null;
          onimportado?.();
        }
      }
      estavaAtivo = s.tarefa.ativo;
      if (s.tarefa.ativo) timer = setTimeout(carregar, 1000);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  onDestroy(() => clearTimeout(timer));

  const importadas = $derived(new Set(s?.importadas.map((i) => i.uf) ?? []));

  function alternar(uf: string) {
    escolhidas = escolhidas.includes(uf) ? escolhidas.filter((u) => u !== uf) : [...escolhidas, uf];
    previa = null;
  }

  async function calcular() {
    if (!escolhidas.length) return;
    calculando = true;
    try {
      previa = await chamar('receita_previa', { ufs: escolhidas });
    } catch (e) {
      tratarErro(e);
    } finally {
      calculando = false;
    }
  }

  async function importar(ufs = escolhidas) {
    if (await executar('receita_importar', { ufs })) {
      estavaAtivo = true;
      carregar();
    }
  }

  async function confirmarRemocao() {
    if (!remover) return;
    removendo = remover;
    const r = await executar('receita_remover', { uf: remover }, `${remover} removida da base local`);
    removendo = null;
    remover = null;
    if (r) carregar();
  }

  async function salvar() {
    if (!cfg) return;
    const r = await executar('sistema_preferencias_salvar', { receita: { ...cfg, limite_disco_gb: Number(cfg.limite_disco_gb), downloads_simultaneos: Number(cfg.downloads_simultaneos) || 3, mes: cfg.mes || null } }, 'Configuração da base salva');
    if (r) carregar();
  }

  const uso = $derived(s && s.limite_bytes > 0 ? Math.min(100, (s.tamanho_banco_bytes / s.limite_bytes) * 100) : 0);
</script>

<section class="card mb-4" id="receita">
  <div class="card-titulo">Base da Receita <span class="font-normal text-texto-3">empresas por estado, usadas nas campanhas</span></div>
  {#if !s || !cfg}
    <Carregando />
  {:else}
    <div class="space-y-4 p-4">
      {#if !compacto}
        <p class="text-[13px] text-texto-2">O Eng baixa os dados abertos do CNPJ da Receita Federal e guarda neste computador só os estabelecimentos <b>ativos</b> dos estados escolhidos. Os arquivos baixados são apagados ao final.</p>
        <div>
          <div class="mb-1 flex justify-between text-[12px]">
            <span>Espaço usado: <b>{tamanho(s.tamanho_banco_bytes)}</b> de {s.limite_bytes ? tamanho(s.limite_bytes) : 'sem limite'}</span>
            {#if s.disco_livre_bytes !== null}<span class="text-texto-3">{tamanho(s.disco_livre_bytes)} livres no disco</span>{/if}
          </div>
          <div class="h-1.5 overflow-hidden rounded-full bg-borda"><div class="h-1.5 rounded-full {uso > 90 ? 'bg-perigo' : 'bg-acento'}" style="width: {uso}%"></div></div>
          <form class="mt-2 flex items-end gap-2" onsubmit={(e) => { e.preventDefault(); salvar(); }}>
            <Campo rotulo="Limite de espaço da base (GB)" dica="Nenhuma importação passa deste limite. 0 = sem limite.">
              <input class="input w-32" type="number" min="0" step="1" bind:value={cfg.limite_disco_gb} />
            </Campo>
            <button class="btn mb-5">Salvar limite</button>
          </form>
        </div>
      {/if}

      {#if s.tarefa.ativo}
        <BarraProgresso p={s.tarefa} oncancelar={() => executar('receita_cancelar', {})} />
      {/if}

      {#if s.importadas.length}
        <table class="tabela">
          <thead><tr><th>Estado</th><th>Dados de</th><th class="num">Empresas ativas</th><th>Importado em</th><th></th></tr></thead>
          <tbody>
            {#each s.importadas as i (i.uf)}
              <tr>
                <td class="font-medium">{i.uf}</td>
                <td>{i.mes}</td>
                <td class="num">{inteiro(i.estabelecimentos)}</td>
                <td>{dataHora(i.importado_em)}</td>
                <td class="text-right whitespace-nowrap">
                  <button class="btn btn-sm" disabled={s.tarefa.ativo} onclick={() => importar([i.uf])}>Atualizar</button>
                  <button class="btn btn-sm btn-fantasma" disabled={s.tarefa.ativo} onclick={() => { remover = i.uf; confirmarAberto = true; }}>{removendo === i.uf ? 'Removendo…' : 'Remover'}</button>
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else if !s.tarefa.ativo}
        <p class="text-[13px] text-texto-2">Nenhum estado importado ainda.</p>
      {/if}

      <div>
        <div class="rotulo">Adicionar estados</div>
        <div class="flex flex-wrap gap-1">
          {#each UFS as uf (uf)}
            <button type="button" disabled={s.tarefa.ativo}
              class="w-10 rounded border py-1 text-[12px] font-medium transition-colors {escolhidas.includes(uf) ? 'border-acento bg-acento text-white' : importadas.has(uf) ? 'border-ok/30 bg-ok-suave text-ok' : 'border-borda hover:border-acento/40'}"
              title={importadas.has(uf) ? 'Já importado (escolha para atualizar)' : ''}
              onclick={() => alternar(uf)}>{uf}</button>
          {/each}
        </div>
        <div class="mt-2 flex items-center gap-2">
          <button class="btn" disabled={!escolhidas.length || calculando || s.tarefa.ativo} onclick={calcular}>{calculando ? 'Consultando a Receita…' : 'Ver quanto vai ocupar'}</button>
          {#if escolhidas.length}<span class="text-[12px] text-texto-3">{escolhidas.join(', ')}</span>{/if}
        </div>
      </div>

      {#if previa}
        <div class="rounded-[2px] border px-3 py-2.5 text-[13px] {previa.cabe ? 'border-borda bg-superficie-2' : 'border-perigo/30 bg-perigo-suave'}">
          <div class="grid gap-1 sm:grid-cols-3">
            <div><div class="rotulo">Download</div><b>{previa.mes ? tamanho(previa.download_bytes) : '—'}</b> <span class="text-texto-3">temporário{previa.mes ? ` · dados de ${previa.mes}` : ''}</span></div>
            <div><div class="rotulo">Espaço na base</div><b>+{tamanho(previa.banco_estimado_bytes)}</b> <span class="text-texto-3">estimado</span></div>
            <div><div class="rotulo">Empresas ativas</div>
              {#each previa.ufs as u (u.uf)}<div>{u.uf}: {u.estimado ? '~' : ''}{inteiro(u.estabelecimentos)}{u.importada ? ' (atualizar)' : ''}</div>{/each}
            </div>
          </div>
          {#if !previa.mes}<p class="mt-2 text-alerta">Não consegui falar com a Receita agora; o tamanho do download aparece na importação.</p>{/if}
          {#if previa.motivo}<p class="mt-2 font-medium text-perigo">{previa.motivo}</p>{/if}
          <div class="mt-2 flex justify-end gap-2">
            <button class="btn btn-primario" disabled={!previa.cabe || s.tarefa.ativo} onclick={() => importar()}>Baixar e importar {escolhidas.join(', ')}</button>
          </div>
          <p class="mt-1 text-right text-[11px] text-texto-3">Leva de alguns minutos a mais de uma hora, conforme a internet. Pode continuar usando o Eng.</p>
        </div>
      {/if}

      {#if !compacto}
        <button type="button" class="link text-[12px]" onclick={() => (avancado = !avancado)}>{avancado ? 'Esconder' : 'Mostrar'} opções avançadas</button>
        {#if avancado}
          <form class="grade-form" onsubmit={(e) => { e.preventDefault(); salvar(); }}>
            <Campo rotulo="Endereço dos dados abertos (WebDAV)" classe="inteiro"><input class="input font-mono text-[12px]" bind:value={cfg.url} /></Campo>
            <Campo rotulo="Endereço de download" classe="inteiro"><input class="input font-mono text-[12px]" bind:value={cfg.url_download} /></Campo>
            <Campo rotulo="Código de compartilhamento" dica="Muda quando a Receita troca a pasta pública"><input class="input font-mono" bind:value={cfg.token} /></Campo>
            <Campo rotulo="Mês fixo" dica="Vazio = o mais recente"><input class="input" bind:value={cfg.mes} placeholder="AAAA-MM" /></Campo>
            <label class="flex items-center gap-2 text-[13px]">Baixar <input class="input w-16" type="number" min="1" max="6" bind:value={cfg.downloads_simultaneos} /> arquivos ao mesmo tempo</label>
            <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={cfg.manter_arquivos} /> Manter os arquivos baixados (acelera importar outro estado no mesmo mês, ocupa ~6 GB)</label>
            <div class="inteiro flex justify-end"><button class="btn">Salvar</button></div>
          </form>
        {/if}
      {/if}
    </div>
  {/if}
</section>

<Confirmar bind:aberto={confirmarAberto} titulo="Remover {remover} da base local?" perigo
  texto="As campanhas já criadas continuam com seus leads; só novas buscas deixam de achar empresas desse estado." rotulo="Remover"
  onconfirmar={confirmarRemocao} />
