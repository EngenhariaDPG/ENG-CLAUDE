<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, noDesktop, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { ArquivoBackup, ConfigAtualizacao, ConfigBackup, ItemSupervisor, Preferencias, StatusAtualizacao } from '$lib/tipos';
  import { dataHora, tamanho } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import BarraProgresso from '$lib/ui/BarraProgresso.svelte';

  let itens = $state<ItemSupervisor[] | null>(null);
  let atu = $state<StatusAtualizacao | null>(null);
  let cfgAtu = $state<ConfigAtualizacao | null>(null);
  let cfgBackup = $state<ConfigBackup | null>(null);
  let backups = $state<{ pasta: string; arquivos: ArquivoBackup[] } | null>(null);
  let fazendoBackup = $state(false);
  let gerandoDiag = $state(false);
  let verificando = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  async function carregar() {
    clearTimeout(timer);
    try {
      const [s, a, p, b] = await Promise.all([
        chamar('sistema_supervisor'),
        chamar('atualizacao_status'),
        chamar('sistema_preferencias'),
        chamar('sistema_backups'),
      ]);
      itens = s.itens;
      atu = a;
      if (!cfgAtu) cfgAtu = p.atualizacao;
      if (!cfgBackup) cfgBackup = p.backup;
      backups = b;
      if (a.tarefa.ativo) timer = setTimeout(carregar, 1000);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  onDestroy(() => clearTimeout(timer));

  async function salvar() {
    if (!cfgAtu || !cfgBackup) return;
    const r = await executar('sistema_preferencias_salvar', {
      atualizacao: cfgAtu,
      backup: { ...cfgBackup, manter_diarios: Number(cfgBackup.manter_diarios), manter_mensais: Number(cfgBackup.manter_mensais) },
    }, 'Configuração salva');
    if (r) {
      cfgAtu = r.atualizacao;
      cfgBackup = r.backup;
    }
  }
  async function backup() {
    fazendoBackup = true;
    const r = await executar('sistema_backup', {});
    fazendoBackup = false;
    if (r) {
      toast.ok(`Backup salvo em ${r.arquivo}`);
      carregar();
    }
  }
  async function diagnostico() {
    gerandoDiag = true;
    const r = await executar('sistema_diagnostico', {});
    gerandoDiag = false;
    if (r) {
      toast.ok('Pacote de diagnóstico gerado (sem senhas). Envie o arquivo para quem dá suporte.');
      if (noDesktop) executar('sistema_abrir_pasta', { caminho: r.arquivo });
    }
  }
  async function verificar() {
    verificando = true;
    try {
      atu = await chamar('atualizacao_verificar');
      if (!atu.disponivel) toast.ok(`Você está na versão mais recente (${atu.versao_atual})`);
    } catch (e) {
      tratarErro(e);
      carregar();
    } finally {
      verificando = false;
    }
  }
  async function baixar() {
    const r = await executar('atualizacao_baixar', {});
    if (r) {
      atu = r;
      carregar();
    }
  }
  async function instalar() {
    const r = await executar('atualizacao_instalar', {}, 'Atualizando: o Eng fecha, instala a versão nova e abre de novo sozinho');
    if (r?.fechar && noDesktop) {
      const { getCurrentWindow } = await import('@tauri-apps/api/window');
      setTimeout(() => getCurrentWindow().close(), 1500);
    }
  }
</script>

<section class="card mb-4" id="sistema">
  <div class="card-titulo">Sistema <button class="link t-legenda font-normal" onclick={carregar}>atualizar</button></div>
  {#if !itens}
    <Carregando />
  {:else}
    <ul class="divide-y divide-borda">
      {#each itens as i (i.id)}
        <li class="flex items-center gap-3 px-4 py-2 t-texto">
          <span class="h-2 w-2 shrink-0 rounded-full {i.ok ? 'bg-ok' : 'bg-perigo'}"></span>
          <span class="w-44 shrink-0 font-medium">{i.nome}</span>
          <span class="min-w-0 flex-1 truncate text-texto-2" title={i.texto}>{i.texto}</span>
        </li>
      {/each}
    </ul>
    <div class="flex flex-wrap items-center justify-between gap-3 border-t border-borda px-4 py-3">
      <p class="t-legenda text-texto-2">Deu problema? Gere o pacote de diagnóstico: versão, configuração sem senhas e os logs. Nada de dados de clientes.</p>
      <button class="btn" disabled={gerandoDiag} onclick={diagnostico}>{gerandoDiag ? 'Gerando…' : 'Gerar diagnóstico'}</button>
    </div>
    <!-- fase 26 (F26-R01): o relatório que confere as bases, os cruzamentos e as fontes -->
    <div class="flex flex-wrap items-center justify-between gap-3 border-t border-borda px-4 py-3">
      <p class="t-legenda text-texto-2">Alguma base ou fonte não funciona? O relatório de funcionamento confere as bases, os cruzamentos e as fontes da internet.</p>
      <a class="btn" href="#/relatorio-funcionamento" data-abrir-relatorio>Relatório de funcionamento</a>
    </div>
  {/if}
</section>

<section class="card mb-4" id="backup">
  <div class="card-titulo">Backup</div>
  {#if cfgBackup && backups}
    <div class="space-y-3 p-4 t-texto">
      <div class="flex flex-wrap items-center justify-between gap-3">
        <p class="text-texto-2">Arquivo .sql em <b class="text-texto">{backups.pasta}</b> (sem a base da Receita e as bases públicas, que podem ser baixadas de novo). Copie para um disco externo ou pasta sincronizada.</p>
        <span class="flex gap-2">
          {#if noDesktop}<button class="btn" onclick={() => backups && executar('sistema_abrir_pasta', { caminho: backups.pasta })}>Abrir pasta</button>{/if}
          <button class="btn btn-primario shrink-0" disabled={fazendoBackup} onclick={backup}>{fazendoBackup ? 'Gerando…' : 'Fazer backup agora'}</button>
        </span>
      </div>
      <div class="flex flex-wrap items-end gap-4">
        <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfgBackup.automatico} /> Backup automático todo dia</label>
        <Campo rotulo="Diários mantidos"><input class="input w-20" type="number" min="1" max="60" bind:value={cfgBackup.manter_diarios} /></Campo>
        <Campo rotulo="Mensais mantidos"><input class="input w-20" type="number" min="0" max="24" bind:value={cfgBackup.manter_mensais} /></Campo>
        <button class="btn" onclick={salvar}>Salvar</button>
      </div>
      {#if backups.arquivos.length}
        <div class="max-h-40 overflow-y-auto rounded-[2px] border border-borda t-legenda">
          {#each backups.arquivos.slice(0, 20) as b (b.nome)}
            <div class="flex justify-between border-b border-borda px-3 py-1 last:border-b-0"><span>{b.nome}{b.automatico ? '' : ' · manual'}</span><span class="text-texto-3">{tamanho(b.bytes)}</span></div>
          {/each}
        </div>
      {:else}<p class="t-legenda text-alerta">Nenhum backup ainda.</p>{/if}
    </div>
  {:else}<Carregando />{/if}
</section>

<section class="card mb-4" id="atualizacao">
  <div class="card-titulo">Atualização</div>
  {#if atu && cfgAtu}
    <div class="space-y-3 p-4 t-texto">
      <div class="flex flex-wrap items-center gap-3">
        <span>Versão instalada: <b>{atu.versao_atual}</b></span>
        {#if atu.disponivel}<span class="rounded-full bg-ok-suave px-2 py-0.5 t-legenda text-ok">Versão {atu.disponivel.versao} disponível</span>{/if}
        {#if atu.verificada_em}<span class="t-legenda text-texto-3">verificado em {dataHora(atu.verificada_em)}</span>{/if}
        <span class="ml-auto flex gap-2">
          <button class="btn" disabled={verificando || !cfgAtu.url} onclick={verificar}>{verificando ? 'Procurando…' : 'Procurar agora'}</button>
          {#if atu.disponivel && !atu.pronta}<button class="btn btn-primario" disabled={atu.tarefa.ativo} onclick={baixar}>Baixar</button>{/if}
          {#if atu.pronta}<button class="btn btn-primario" onclick={instalar}>Instalar e reiniciar</button>{/if}
        </span>
      </div>
      {#if atu.disponivel?.notas}<p class="whitespace-pre-line rounded-[2px] bg-superficie-2 px-3 py-2 t-legenda">{atu.disponivel.notas}</p>{/if}
      {#if atu.tarefa.ativo}<BarraProgresso p={atu.tarefa} />{:else if atu.tarefa.erro}<p class="t-legenda text-perigo">{atu.tarefa.erro}</p>{/if}
      {#if atu.erro}<p class="t-legenda text-alerta">{atu.erro}</p>{/if}
      <div class="flex flex-wrap items-end gap-3">
        <Campo rotulo="Endereço do manifesto de versões" dica="versao.json com versão, url e sha256 do instalador. O arquivo baixado é conferido antes de instalar; antes de trocar de versão o Eng faz um backup." classe="min-w-80 flex-1">
          <input class="input" bind:value={cfgAtu.url} placeholder="https://…/versao.json" />
        </Campo>
        <label class="flex items-center gap-2 pb-2"><input type="checkbox" bind:checked={cfgAtu.verificar} /> Procurar sozinho uma vez por dia</label>
        <button class="btn mb-0.5" onclick={salvar}>Salvar</button>
      </div>
    </div>
  {:else}<Carregando />{/if}
</section>
