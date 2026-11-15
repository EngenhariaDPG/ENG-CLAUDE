<script lang="ts">
  // A janela do Eng ERP: abertura enquanto o banco liga, depois o menu do topo, a tela da rota e o
  // rodapé. Mesmo estilo do Eng Comercial (componentes de `$lib/ui`), com o nome, os ícones e a paleta
  // do ERP.
  import { onMount } from 'svelte';
  import { chamar } from './api';
  import type { StatusErp } from './gerado/api';
  import { rota, ir } from '$lib/rota.svelte';
  import { casar } from '$lib/roteador';
  import Abertura from '$lib/ui/Abertura.svelte';
  import MenuSuperior from '$lib/ui/MenuSuperior.svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import Icone from './ui/Icone.svelte';
  import Prumo from '$lib/prumo/Prumo.svelte';
  import BotaoPrumo from '$lib/prumo/BotaoPrumo.svelte';
  import { ROTAS, menuPorGrupo } from './rotas';

  /** A cor do acento do ERP na abertura (a abertura é sempre escura). */
  const COR = '#8b98ff';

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
      status = await chamar('sistema_status');
      falha = null;
      // banco ligando: pergunta de novo em 1 s; depois, a cada 20 s (o rodapé mostra a situação)
      espera = setTimeout(carregarStatus, status.iniciando ? 1000 : 20000);
    } catch (e) {
      falha = (e as Error).message;
      espera = setTimeout(carregarStatus, 3000);
    }
  }
  onMount(carregarStatus);

  const grupos = menuPorGrupo();
  const atalhos = grupos.flatMap((g) => g.itens).filter((i) => i.tecla);
  const atual = $derived(casar(ROTAS, rota.caminho));
  const secao = $derived('/' + (atual?.rota.secao ?? rota.partes[0] ?? ''));
  const ativo = (c: string) => (c === '/' ? secao === '/' : secao === c);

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
      <h1 class="mb-2 text-base font-semibold">Não consegui iniciar o Eng ERP</h1>
      <p class="mb-4 text-[13px] text-texto-2">{falha}</p>
      <button class="btn btn-primario" onclick={carregarStatus}>Tentar de novo</button>
    </div>
  </div>
{:else if !status || status.iniciando}
  <Abertura nome="Eng ERP" subtitulo="Orçamentos · Contratos · Ordens de serviço" icone="/icone-erp.svg" cor={COR}
    etapa={status?.etapa ?? 'Ligando o Eng ERP…'} versao={status?.versao ?? ''}
    detalhe="O banco de dados roda neste computador e liga junto com o programa." />
{:else if !status.conectado}
  <div class="flex h-full items-center justify-center p-8">
    <div class="card max-w-lg p-6">
      <h1 class="mb-2 text-base font-semibold">O banco de dados do Eng ERP não ligou</h1>
      <p class="mb-4 text-[13px] text-texto-2">{status.erro ?? 'Motivo desconhecido.'}</p>
      <button class="btn btn-primario" onclick={carregarStatus}>Tentar de novo</button>
    </div>
  </div>
{:else}
  <div class="flex h-full flex-col">
    <header class="relative z-30 flex h-11 shrink-0 items-center gap-3 border-b border-borda bg-barra px-3">
      <a href="#/" class="flex shrink-0 items-center gap-2" title="Início">
        <img src="/icone-erp.svg" alt="" class="h-5 w-5" />
        <span class="text-[13px] font-semibold">Eng ERP</span>
      </a>
      <span class="h-5 border-l border-borda"></span>
      <MenuSuperior {grupos} {ativo} icones={Icone} />
      <div class="ml-auto"></div>
      <BotaoPrumo programa={PRUMO.programa} />
      <button class="btn btn-fantasma btn-sm" onclick={alternarTema} aria-label="Alternar tema" title={escuro ? 'Tema claro' : 'Tema grafite'}>
        <Icone nome={escuro ? 'sol' : 'lua'} tamanho={14} />
      </button>
    </header>
    <main class="min-h-0 flex-1 overflow-y-auto">
      {#key rota.caminho.split('?')[0]}
        {#if atual}
          {@const Tela = atual.rota.tela}
          <Tela {...atual.props} />
        {:else}
          <div class="p-8 text-texto-2">Página não encontrada. <a class="link" href="#/">Voltar ao início</a></div>
        {/if}
      {/key}
    </main>
    <footer class="flex h-6 shrink-0 items-center gap-4 overflow-hidden border-t border-borda bg-barra px-3 font-mono text-[11px] whitespace-nowrap text-texto-3">
      <span><span class="text-ok">●</span> Banco ligado</span>
      <span class="hidden sm:inline">{status.conexao?.banco}@{status.conexao?.host}:{status.conexao?.porta}</span>
      {#if status.disco && status.disco.nivel !== 'ok'}<span class="text-alerta">{status.disco.mensagem}</span>{/if}
      <span class="hidden md:inline"><span class="kbd">Alt 1–9</span> telas</span>
      <span class="ml-auto">Eng ERP {status.versao}</span>
    </footer>
  </div>
{/if}
{#if status?.conectado && !status.iniciando}<Prumo {...PRUMO} />{/if}
<Toasts />
