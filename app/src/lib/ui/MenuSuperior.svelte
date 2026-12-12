<script lang="ts">
  // O menu do topo dos dois programas (fase 21, no lugar dos grupos da 2.34): um botão Áreas e, ao lado, o nome
  // da tela aberta. O botão abre um painel com todas as telas do menu em blocos, na ordem e nos grupos do menu
  // (`areas.ts`). Assim o topo e a tela Hoje mostram as áreas do mesmo jeito, e não há dois menus diferentes.
  // Fecha com Esc (o foco volta ao botão), com clique fora, ao escolher uma tela ou quando a rota muda (Alt+número).
  // As setas andam entre os blocos.
  import { tick } from 'svelte';
  import Icone from './Icone.svelte';
  import IconeApp from './IconeApp.svelte';
  import { ICONE_DO_CAMINHO } from './iconesApp';
  import { areaAtual, secoesDasAreas, type GrupoDeAreas } from './areas';

  // os grupos vêm de cada programa (o menu; no ERP, também as abas com ícone próprio); `ativo` diz se um caminho é a
  // seção aberta; `aberta`, o padrão da rota aberta (para a aba com área própria, como Obras)
  let { grupos, ativo, aberta }: { grupos: GrupoDeAreas[]; ativo: (caminho: string) => boolean; aberta?: string } = $props();

  let aberto = $state(false);
  let botao: HTMLButtonElement | undefined = $state();
  let painel: HTMLElement | undefined = $state();

  const secoes = $derived(secoesDasAreas(grupos));
  const atual = $derived(areaAtual(grupos, ativo, aberta));

  /** Os blocos do painel, na ordem da tela (para as setas). */
  function blocos(): HTMLAnchorElement[] {
    return [...(painel?.querySelectorAll<HTMLAnchorElement>('[data-area]') ?? [])];
  }

  async function abrir() {
    aberto = true;
    await tick();
    // o foco vai para a tela aberta, ou para a primeira
    (painel?.querySelector<HTMLAnchorElement>('[data-area][aria-current=page]') ?? blocos()[0])?.focus();
  }
  function fechar() {
    aberto = false;
  }
  function alternar() {
    if (aberto) fechar();
    else abrir();
  }

  /** Clique fora do botão e do painel fecha (F21-R02). */
  function foraDoPainel(e: MouseEvent) {
    const alvo = e.target as Node;
    if (aberto && !painel?.contains(alvo) && !botao?.contains(alvo)) fechar();
  }

  /** Esc fecha e devolve o foco ao botão; as setas andam entre os blocos. */
  function teclaNoPainel(e: KeyboardEvent) {
    if (!aberto) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      fechar();
      botao?.focus();
      return;
    }
    const passo = e.key === 'ArrowRight' || e.key === 'ArrowDown' ? 1 : e.key === 'ArrowLeft' || e.key === 'ArrowUp' ? -1 : 0;
    if (!passo) return;
    const todos = blocos();
    if (!todos.length) return;
    e.preventDefault();
    const i = todos.indexOf(document.activeElement as HTMLAnchorElement);
    todos[i < 0 ? 0 : (i + passo + todos.length) % todos.length].focus();
  }
</script>

<!-- a troca de rota (um bloco, Alt+número, a busca) fecha o painel -->
<svelte:window onmousedown={foraDoPainel} onkeydown={teclaNoPainel} onhashchange={fechar} />

<div class="flex min-w-0 items-center gap-2.5">
  <button type="button" bind:this={botao} data-botao-areas aria-haspopup="true" aria-expanded={aberto}
    title="Todas as áreas"
    class="flex h-7 shrink-0 items-center gap-1.5 rounded-[2px] px-2.5 t-texto whitespace-nowrap transition-colors
      {aberto ? 'bg-superficie-2 text-texto' : 'text-texto-2 hover:bg-superficie-2 hover:text-texto'}"
    onclick={alternar}>
    <Icone nome="painel" tamanho={14} />Áreas<Icone nome="seta-baixo" tamanho={11} />
  </button>
  <!-- F21-R01: o nome da tela aberta, com o ícone da área quando ela tem um -->
  {#if atual}
    <span class="flex min-w-0 items-center gap-1.5 t-texto font-semibold whitespace-nowrap" data-area-atual>
      {#if ICONE_DO_CAMINHO[atual.caminho]}<IconeApp nome={ICONE_DO_CAMINHO[atual.caminho]} tamanho={20} />{/if}
      <span class="truncate">{atual.rotulo}</span>
    </span>
  {/if}
</div>

{#if aberto}
  <!-- F21-R02: o painel cobre a tela abaixo do topo; o fundo escurecido mostra que um clique fora fecha -->
  <div class="fixed inset-x-0 top-11 bottom-0 z-40 bg-black/30 px-3 pt-2">
    <nav bind:this={painel} aria-label="Todas as áreas" data-painel-areas
      class="mx-auto max-h-full max-w-[1120px] overflow-y-auto rounded-[10px] border border-borda bg-superficie p-4 shadow-lg">
      {#each secoes as s (s.id)}
        <!-- uma linha separa as seções: a seção sem título não parece parte da de cima -->
        <section class="border-t border-borda pt-3 mt-3 first:mt-0 first:border-t-0 first:pt-0">
          {#if s.titulo}<h2 class="mb-2 t-legenda font-semibold text-texto-3">{s.titulo}</h2>{/if}
          <div class="grid grid-cols-[repeat(auto-fill,minmax(230px,1fr))] gap-2">
            {#each s.itens as i (i.caminho)}
              <a href={'#' + i.caminho} data-area={i.caminho} aria-current={atual?.caminho === i.caminho ? 'page' : undefined}
                onclick={fechar}
                class="flex items-center gap-3 rounded-[8px] border p-2.5 outline-none transition-colors
                  focus-visible:outline-2 focus-visible:outline-acento
                  {atual?.caminho === i.caminho ? 'border-acento bg-acento-suave' : 'border-borda hover:border-borda-forte hover:bg-superficie-2'}">
                <!-- a área com ícone próprio aparece com ele (fase 19); as outras telas, com o ícone comum no mesmo tamanho -->
                {#if ICONE_DO_CAMINHO[i.caminho]}
                  <IconeApp nome={ICONE_DO_CAMINHO[i.caminho]} tamanho={36} />
                {:else}
                  <span class="inline-flex h-9 w-9 flex-none items-center justify-center rounded-[22%] bg-superficie-2 text-texto-2">
                    <Icone nome={i.icone} tamanho={18} />
                  </span>
                {/if}
                <div class="min-w-0 flex-1 truncate t-texto font-semibold">{i.rotulo}</div>
                {#if i.tecla}<div class="kbd" title="Atalho">Alt {i.tecla}</div>{/if}
              </a>
            {/each}
          </div>
        </section>
      {/each}
    </nav>
  </div>
{/if}
