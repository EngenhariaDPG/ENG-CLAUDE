<script lang="ts">
  // A janela do Eng ERP: abertura enquanto o banco liga, depois o menu do topo, a tela da rota e o
  // rodapé. Mesmo estilo do Eng CRM (componentes de `$lib/ui`), com o nome, os ícones e a paleta do
  // ERP. 1.4 (ADR 0049): à direita da barra, a busca (Ctrl+K), o sininho, o Prumo, a ajuda e a
  // engrenagem; abas no alto das telas irmãs (Lista · Mapa); a tela inicial escolhida.
  import { onMount } from 'svelte';
  import { chamar, noDesktop } from './api';
  import type { StatusErp } from './gerado/api';
  import { rota, ir } from '$lib/rota.svelte';
  import { abasDoConjunto, casar } from '$lib/roteador';
  import Abertura from '$lib/ui/Abertura.svelte';
  import { etapaDaAbertura } from '$lib/abertura';
  import MenuSuperior from '$lib/ui/MenuSuperior.svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import Paleta from '$lib/ui/Paleta.svelte';
  import Criar from './ui/criar/Criar.svelte';
  import AssistenteErp from './ui/assistente/AssistenteErp.svelte';
  import { assistente, conferirPrimeiraAbertura } from './assistente.svelte';
  import AbasDaSecao from '$lib/ui/AbasDaSecao.svelte';
  import Sininho from '$lib/ui/Sininho.svelte';
  import { carregarHoje, pendencias } from './hoje';
  import { buscarNoErp } from './busca';
  import { caminhoInicial } from './recentes';
  import Icone from '$lib/ui/Icone.svelte';
  import Prumo from '$lib/prumo/Prumo.svelte';
  import BotaoPrumo from '$lib/prumo/BotaoPrumo.svelte';
  import { ROTAS, areasPorGrupo, menuPorGrupo } from './rotas';


  // O Prumo no ERP (0.8, ADR 0044): o mesmo painel do Eng CRM, com o que ele sabe fazer aqui.
  const PRUMO = {
    programa: 'Eng ERP',
    chave: 'eng-erp-prumo',
    apresentacao:
      'Tiro dúvidas sobre o Eng ERP e faço coisas por você: procuro clientes, orçamentos, contratos e OS, mostro os resumos, cadastro e edito clientes, gero as OS do período e abro a tela certa.',
    sugestoes: [
      'Como eu faço um contrato recorrente?',
      'Quais OS estão atrasadas?',
      'Quais contratos vencem nos próximos meses?',
      'Cadastre o cliente Condomínio Exemplo, de Juiz de Fora/MG',
    ],
  };

  let status = $state<StatusErp | null>(null);
  let falha = $state<string | null>(null);
  let escuro = $state(document.documentElement.classList.contains('dark'));

  let espera: ReturnType<typeof setTimeout> | undefined;
  async function carregarStatus() {
    clearTimeout(espera);
    try {
      const antes = status;
      status = await chamar('sistema_status');
      falha = null;
      // F7-R05: na primeira vez que o banco fica pronto, confere se é a primeira abertura
      if (status.conectado && !status.iniciando && !(antes?.conectado && !antes.iniciando)) conferirPrimeiraAbertura().catch(() => {});
      // banco ligando: pergunta de novo em 1 s; depois, a cada 20 s (o rodapé mostra a situação)
      espera = setTimeout(carregarStatus, status.iniciando ? 1000 : 20000);
    } catch (e) {
      falha = (e as Error).message;
      espera = setTimeout(carregarStatus, 3000);
    }
  }
  onMount(carregarStatus);

  // a tela pedida na linha de comando (1.6, F5-R07: o "Abrir no Eng ERP" do Eng CRM) vale mais
  // que a tela inicial escolhida (Configurações → Tela inicial), que só vale ao abrir na raiz
  onMount(() => {
    const pedida = window.__ENG_ROTA__;
    if (pedida) ir(pedida);
    else if (rota.caminho === '/') {
      const c = caminhoInicial();
      if (c !== '/') ir(c);
    }
    if (!noDesktop) return;
    // o Eng ERP foi aberto de novo com uma tela pedida: a janela aberta vai para ela
    let parar: (() => void) | undefined;
    import('@tauri-apps/api/event').then(({ listen }) =>
      listen<string>('eng:rota', (e) => ir(e.payload)).then((f) => (parar = f)),
    );
    return () => parar?.();
  });

  const grupos = menuPorGrupo();
  // o botão Áreas do topo (fase 21): o menu e as abas com ícone próprio, os mesmos blocos da tela Hoje
  const areas = areasPorGrupo();
  // Alt+número: os itens do menu e as telas da engrenagem que guardaram a tecla delas
  const atalhos = [
    ...grupos.flatMap((g) => g.itens).filter((i) => i.tecla),
    ...ROTAS.filter((r) => r.tecla).map((r) => ({ tecla: r.tecla, caminho: r.padrao })),
  ];
  // a paleta do Ctrl+K: as telas do menu, as da engrenagem e os atalhos de criar
  const atalhosDaPaleta = [
    ...grupos.flatMap((g) => g.itens).map((i) => ({ grupo: 'Ir para', rotulo: i.rotulo, caminho: i.caminho })),
    ...[['Mapa dos clientes', '/mapa'], ['Mapa dos projetos', '/projetos/mapa'], ['Dados da empresa', '/empresa'], ['Catálogo de serviços', '/catalogo'],
      ['Custo da hora', '/custo-hora'], ['Integração com o Eng CRM', '/crm'], ['Configurações', '/config'], ['Ajuda (manual)', '/ajuda']]
      .map(([rotulo, caminho]) => ({ grupo: 'Ir para', rotulo, caminho })),
    ...[['Novo orçamento', '/orcamentos/novo'], ['Novo contrato', '/contratos/novo'], ['Nova OS', '/os/nova'], ['Novo cliente', '/clientes/novo'], ['Novo projeto', '/projetos/novo'], ['Novo serviço no catálogo', '/catalogo/novo']]
      .map(([rotulo, caminho]) => ({ grupo: 'Criar', rotulo, caminho })),
  ];
  let paleta = $state(false);
  const atual = $derived(casar(ROTAS, rota.caminho));
  const secao = $derived('/' + (atual?.rota.secao ?? rota.partes[0] ?? ''));
  const ativo = (c: string) => (c === '/' ? secao === '/' : secao === c);
  // as abas do conjunto da tela (1.4): Projetos e Clientes → Lista · Mapa
  const abas = $derived(atual?.rota.aba ? abasDoConjunto(atual.rota.aba.grupo, ROTAS) : []);

  function alternarTema() {
    escuro = !escuro;
    document.documentElement.classList.toggle('dark', escuro);
    try {
      localStorage.setItem('eng-erp-tema', escuro ? 'escuro' : 'claro');
    } catch {
      /* sem storage */
    }
  }

  function tecla(e: KeyboardEvent) {
    // Ctrl+K: a busca e os comandos (1.4)
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'k') {
      e.preventDefault();
      paleta = !paleta;
      return;
    }
    // F1: a Ajuda (o manual do ERP), de qualquer tela
    if (e.key === 'F1') {
      e.preventDefault();
      ir('/ajuda');
      return;
    }
    if (!e.altKey || !/^[0-9]$/.test(e.key) || document.querySelector('[role=dialog]')) return;
    const a = atalhos.find((x) => x.tecla === e.key);
    if (a) {
      e.preventDefault();
      ir(a.caminho);
    }
  }
</script>

<svelte:window onkeydown={tecla} />

{#if falha && !status}
  <div class="flex h-full items-center justify-center p-8">
    <div class="card max-w-md p-6 text-center">
      <h1 class="mb-2 t-cartao font-semibold">Não consegui iniciar o Eng ERP</h1>
      <p class="mb-4 t-texto text-texto-2">{falha}</p>
      <button class="btn btn-primario" onclick={carregarStatus}>Tentar de novo</button>
    </div>
  </div>
{:else if !status || status.iniciando}
  <Abertura programa="erp" etapa={etapaDaAbertura('erp', status)} versao={status?.versao ?? ''} />
{:else if !status.conectado}
  <div class="flex h-full items-center justify-center p-8">
    <div class="card max-w-lg p-6">
      <h1 class="mb-2 t-cartao font-semibold">O banco de dados do Eng ERP não ligou</h1>
      <p class="mb-4 t-texto text-texto-2">{status.erro ?? 'Motivo desconhecido.'}</p>
      <button class="btn btn-primario" onclick={carregarStatus}>Tentar de novo</button>
    </div>
  </div>
{:else}
  <div class="flex h-full flex-col">
    <header class="relative z-30 flex h-11 shrink-0 items-center gap-3 border-b border-borda bg-barra px-3">
      <!-- o logotipo do programa (F6-R07): a única coisa da barra que muda entre o CRM e o ERP -->
      <a href="#/" class="flex shrink-0 items-center gap-2" title="Hoje" data-logotipo>
        <img src="/icone-erp.svg" alt="" class="h-5 w-5" />
        <span class="t-texto font-semibold">Eng ERP</span>
      </a>
      <span class="h-5 border-l border-borda"></span>
      <MenuSuperior grupos={areas} {ativo} aberta={atual?.rota.padrao} />
      <div class="ml-auto"></div>
      <button class="flex h-7 w-full max-w-56 min-w-32 items-center gap-2 rounded-[2px] border border-borda bg-superficie px-2 t-legenda text-texto-3 hover:border-acento/50"
        onclick={() => (paleta = true)}>
        <Icone nome="busca" tamanho={13} />
        <span class="flex-1 truncate text-left">Buscar cliente, projeto, OS…</span>
        <span class="kbd">Ctrl K</span>
      </button>
      <Sininho carregar={async () => pendencias(await carregarHoje())} />
      <BotaoPrumo programa={PRUMO.programa} />
      <a href="#/ajuda" class="btn btn-fantasma btn-sm" aria-label="Ajuda (F1)" title="Ajuda (F1)"><Icone nome="ajuda" tamanho={14} /></a>
      <a href="#/config" class="btn btn-fantasma btn-sm {secao === '/config' ? 'text-acento' : ''}" aria-label="Configurações" title="Configurações">
        <Icone nome="config" tamanho={14} />
      </a>
      <button class="btn btn-fantasma btn-sm" onclick={alternarTema} aria-label="Alternar tema" title={escuro ? 'Tema claro' : 'Tema grafite'}>
        <Icone nome={escuro ? 'sol' : 'lua'} tamanho={14} />
      </button>
    </header>
    <main class="min-h-0 flex-1 overflow-y-auto">
      {#key rota.caminho.split('?')[0]}
        {#if atual}
          {@const Tela = atual.rota.tela}
          {#if abas.length > 1}<AbasDaSecao {abas} atual={atual.rota.padrao} />{/if}
          <Tela {...atual.props} />
        {:else}
          <div class="p-8 text-texto-2">Página não encontrada. <a class="link" href="#/">Voltar ao início</a></div>
        {/if}
      {/key}
    </main>
    <footer class="flex h-6 shrink-0 items-center gap-4 overflow-hidden border-t border-borda bg-barra px-3 font-mono t-legenda whitespace-nowrap text-texto-3">
      <!-- 1.4: nada técnico no rodapé (o banco aparece só se houver problema, na tela de erro) -->
      <span><span class="text-ok">●</span> Tudo certo</span>
      {#if status.disco && status.disco.nivel !== 'ok'}<span class="text-alerta">{status.disco.mensagem}</span>{/if}
      <span class="hidden md:inline"><span class="kbd">Ctrl K</span> buscar · <span class="kbd">Alt 0–9</span> telas · <span class="kbd">Ctrl J</span> Prumo · <span class="kbd">F1</span> ajuda</span>
      <span class="ml-auto">Eng ERP {status.versao}</span>
    </footer>
  </div>
{/if}
{#if status?.conectado && !status.iniciando}
  <Prumo {...PRUMO} />
  <!-- F6-R04: a janela curta de criar (cliente, projeto, orçamento, contrato, OS) -->
  <Criar />
  <!-- F7-R05: o assistente da primeira abertura (abre sozinho uma vez; depois, pela engrenagem) -->
  {#if assistente.aberto}<AssistenteErp />{/if}
  <Paleta bind:aberto={paleta} atalhos={atalhosDaPaleta} buscador={buscarNoErp} placeholder="Buscar cliente, projeto, orçamento, contrato, OS, documento… ou um comando" />
{/if}
<Toasts />
