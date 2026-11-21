<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar, noDesktop } from './lib/api';
  import { rota, ir } from './lib/rota.svelte';
  import { pertence, programaAtual } from './lib/programas';
  import { casar } from './lib/roteador';
  import { ROTAS, abasDoConjunto, atalhosDaPaleta, menu as menuDaTabela, menuPorGrupo, teclasDasAbas } from './modulos/rotas';
  import type { StatusSistema } from './lib/tipos';
  import Icone from './lib/ui/Icone.svelte';
  import MenuSuperior from './lib/ui/MenuSuperior.svelte';
  import AbasDaSecao from './lib/ui/AbasDaSecao.svelte';
  import Paleta from './lib/ui/Paleta.svelte';
  import Toasts from './lib/ui/Toasts.svelte';
  import Abertura from './lib/ui/Abertura.svelte';
  import { etapaDaAbertura } from './lib/abertura';
  import AssistenteCrm from './modulos/sistema/assistente/AssistenteCrm.svelte';
  import { assistente, conferirPrimeiraAbertura } from './modulos/sistema/assistente.svelte';
  import Prumo from './lib/prumo/Prumo.svelte';
  import BotaoPrumo from './lib/prumo/BotaoPrumo.svelte';
  import Sininho from './lib/ui/Sininho.svelte';
  import { carregarHojeCrm, pendenciasCrm } from './modulos/painel/hoje';
  import { caminhoInicialCrm } from './modulos/painel/inicio';
  import Setup from './modulos/sistema/telas/Setup.svelte';

  let status = $state<StatusSistema | null>(null);
  let falhaInicial = $state<string | null>(null);
  let paleta = $state(false);
  let escuro = $state(document.documentElement.classList.contains('dark'));

  let espera: ReturnType<typeof setTimeout> | undefined;
  async function carregarStatus() {
    clearTimeout(espera);
    try {
      const antes = status;
      status = await chamar('sistema_status');
      falhaInicial = null;
      // F7-R06: na primeira vez que o banco fica pronto, confere se é a primeira abertura
      if (status.conectado && !status.iniciando && !(antes?.conectado && !antes.iniciando)) conferirPrimeiraAbertura().catch(() => {});
      // banco ainda ligando (PostgreSQL embutido): consulta de novo em 1 s; depois, a cada 15 s
      // (o vigia do banco e o espaço em disco aparecem na faixa de aviso)
      const religando = status.banco?.situacao === 'religando' || status.banco?.situacao === 'falhou';
      espera = setTimeout(carregarStatus, status.iniciando ? 1000 : religando ? 3000 : 15000);
    } catch (e) {
      falhaInicial = (e as Error).message;
    }
  }
  onMount(carregarStatus);

  // programa desta janela (o Eng Comercial, ADR 0025; no navegador, tudo)
  const prog = programaAtual();
  onMount(() => {
    const pedida = window.__ENG_ROTA__;
    if (pedida) ir(pedida);
    else if (rota.caminho === '/' && prog.inicio !== '/') ir(prog.inicio);
    // a tela inicial escolhida (Configurações → Tela inicial, 2.43): só ao abrir na raiz do CRM completo
    else if (rota.caminho === '/' && caminhoInicialCrm() !== '/') ir(caminhoInicialCrm());
    if (!noDesktop) return;
    // o Eng foi aberto de novo com uma tela pedida (`--rota`): a janela aberta vai para ela
    let parar: (() => void) | undefined;
    import('@tauri-apps/api/event').then(({ listen }) =>
      listen<string>('eng:rota', (e) => ir(e.payload)).then((f) => (parar = f)),
    );
    return () => parar?.();
  });

  // menu, teclas e seção acesa saem da tabela de rotas dos módulos (`modulos/*/rotas.ts`)
  const menuCompleto = menuDaTabela().map((m) => ({ rota: m.caminho, rotulo: m.rotulo, icone: m.icone, tecla: m.tecla ?? '' }));
  const menu = menuCompleto.filter((m) => pertence(prog, m.rota));
  // Alt+número: os itens do menu e as abas que não estão nele (a Agenda, Alt+2)
  const teclas = [...menu.map((m) => ({ tecla: m.tecla, caminho: m.rota })), ...teclasDasAbas()].filter((t) => t.tecla && pertence(prog, t.caminho));
  // menu do topo por grupos (2.34): só as telas deste programa
  const grupos = menuPorGrupo((c) => pertence(prog, c));

  const atual = $derived(status ? casar(ROTAS, rota.caminho, { status, recarregarStatus: carregarStatus }) : null);
  const secao = $derived('/' + (atual?.rota.secao ?? rota.partes[0] ?? ''));
  // as abas do conjunto da tela (2.42): Hoje · Agenda, Lista · Mapa, Campanhas · Personas · Setores
  const abas = $derived(atual?.rota.aba ? abasDoConjunto(atual.rota.aba.grupo).filter((a) => pertence(prog, a.caminho)) : []);
  const iconePrograma = `/icones/${prog.id === 'comercial' ? 'comercial' : 'eng'}.png`;
  const bancoOk = $derived(!status?.banco || status.banco.situacao === 'ok');
  function ativo(r: string) {
    return r === '/' ? secao === '/' : secao === r;
  }


  function alternarTema() {
    escuro = !escuro;
    document.documentElement.classList.toggle('dark', escuro);
    try {
      localStorage.setItem('eng-tema', escuro ? 'escuro' : 'claro');
    } catch {
      /* sem storage */
    }
  }

  function emCampo(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    return t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT' || t.isContentEditable);
  }

  function tecla(e: KeyboardEvent) {
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      paleta = !paleta;
      return;
    }
    if (paleta || emCampo(e) || document.querySelector('[role=dialog]')) return;
    if (e.key === '/') {
      e.preventDefault();
      paleta = true;
    } else if (e.altKey && /^[0-9]$/.test(e.key)) {
      e.preventDefault();
      const m = teclas.find((x) => x.tecla === e.key);
      if (m) ir(m.caminho);
    } else if (e.key.toLowerCase() === 'n' && !e.ctrlKey && !e.altKey && !e.metaKey) {
      // "N" = novo registro no contexto atual: cada tela escuta este evento
      e.preventDefault();
      window.dispatchEvent(new CustomEvent('eng:novo'));
    }
  }
</script>

<svelte:window onkeydown={tecla} />

{#if falhaInicial}
  <div class="flex h-full items-center justify-center p-8">
    <div class="card max-w-md p-6 text-center">
      <h1 class="mb-2 t-cartao font-semibold">Não consegui iniciar o Eng</h1>
      <p class="mb-4 t-texto text-texto-2">{falhaInicial}</p>
      <button class="btn btn-primario" onclick={carregarStatus}>Tentar de novo</button>
    </div>
  </div>
{:else if !status}
  <Abertura programa="crm" etapa={etapaDaAbertura('crm', null)} />
{:else if status.iniciando}
  <Abertura programa="crm" etapa={etapaDaAbertura('crm', status)} versao={status.versao} />
{:else if !status.conectado}
  <Setup {status} onconectado={carregarStatus} />
{:else}
  <div class="flex h-full flex-col">
    <header class="relative z-30 flex h-11 shrink-0 items-center gap-3 border-b border-borda bg-barra px-3">
      <!-- o logotipo do programa (F6-R07): a única coisa da barra que muda entre o CRM e o ERP -->
      <a href="#/" class="flex shrink-0 items-center gap-2" title="Hoje" data-logotipo>
        <img src={iconePrograma} alt="" class="h-5 w-5" />
        <span class="t-texto font-semibold">{prog.nome}</span>
      </a>
      <span class="h-5 border-l border-borda"></span>
      <MenuSuperior {grupos} ativo={ativo} />
      <div class="ml-auto"></div>
      <button class="flex h-7 w-full max-w-64 min-w-36 items-center gap-2 rounded-[2px] border border-borda bg-superficie px-2 t-legenda text-texto-3 hover:border-acento/50"
        onclick={() => (paleta = true)}>
        <Icone nome="busca" tamanho={13} />
        <span class="flex-1 truncate text-left">Buscar comando, empresa, proposta…</span>
        <span class="kbd">Ctrl K</span>
      </button>
      <!-- 2.42: o Prumo fica sempre na barra (antes flutuava no canto só no painel) e a engrenagem
           abre as Configurações, que saíram do menu (ADR 0049) -->
      <BotaoPrumo />
      <!-- 2.43 (F4-R03): o sininho com o que precisa de você, o mesmo do ERP -->
      {#if pertence(prog, '/')}<Sininho carregar={async () => pendenciasCrm(await carregarHojeCrm())} />{/if}
      <a href="#/config" class="btn btn-fantasma btn-sm {secao === '/config' ? 'text-acento' : ''}" aria-label="Configurações" title="Configurações">
        <Icone nome="config" tamanho={14} />
      </a>
      <button class="btn btn-fantasma btn-sm" onclick={alternarTema} aria-label="Alternar tema" title={escuro ? 'Tema claro (papel)' : 'Tema grafite'}>
        <Icone nome={escuro ? 'sol' : 'lua'} tamanho={14} />
      </button>
    </header>
    <div class="flex min-h-0 flex-1">

    <div class="flex min-w-0 flex-1 flex-col">
      {#if status.banco?.situacao === 'religando' || status.banco?.situacao === 'falhou'}
        <div class="flex items-center gap-2 border-b border-perigo/30 bg-perigo-suave px-4 py-2 t-texto text-perigo" role="alert">
          {#if status.banco.situacao === 'religando'}<span class="inline-block h-3 w-3 animate-spin rounded-full border-2 border-perigo/30 border-t-perigo"></span>{/if}
          {status.banco.mensagem ?? 'O banco de dados parou.'}
        </div>
      {:else if status.disco && status.disco.nivel !== 'ok'}
        <div class="border-b px-4 py-2 t-texto {status.disco.nivel === 'critico' ? 'border-perigo/30 bg-perigo-suave text-perigo' : 'border-alerta/30 bg-alerta-suave text-alerta'}" role="alert">
          {status.disco.mensagem}
        </div>
      {/if}
      <main class="min-h-0 flex-1 overflow-y-auto">
        {#key rota.caminho.split('?')[0]}
          {#if atual}
            {@const Tela = atual.rota.tela}
            {#if abas.length > 1}<AbasDaSecao {abas} atual={atual.rota.padrao} />{/if}
            <Tela {...atual.props} />
          {:else}
            <div class="p-8 text-texto-2">Página não encontrada. <a class="link" href="#/">Voltar ao painel</a></div>
          {/if}
        {/key}
      </main>
    </div>
    </div>
    <footer class="flex h-6 shrink-0 items-center gap-4 overflow-hidden border-t border-borda bg-barra px-3 font-mono t-legenda whitespace-nowrap text-texto-3">
      <!-- 2.42: nada técnico no rodapé (o banco e a porta estão em Configurações → Banco de dados) -->
      <span><span class={bancoOk ? 'text-ok' : 'text-perigo'}>●</span> {bancoOk ? 'Tudo certo' : 'Banco parado'}</span>
      <span class="hidden md:inline"><span class="kbd">Ctrl K</span> buscar · <span class="kbd">N</span> novo · <span class="kbd">Alt 0–9</span> telas · <span class="kbd">Ctrl J</span> Prumo</span>
      <span class="ml-auto">{prog.nome} {status.versao}</span>
    </footer>
  </div>
  <Paleta bind:aberto={paleta} atalhos={atalhosDaPaleta()} />
  <!-- F7-R06: o assistente da primeira abertura (abre sozinho uma vez; depois, pela engrenagem) -->
  {#if assistente.aberto}<AssistenteCrm />{/if}
{/if}
{#if !falhaInicial && status?.conectado && !status.iniciando}<Prumo />{/if}
<Toasts />
