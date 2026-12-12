<script lang="ts">
  // Menu do topo por grupos (2.34, no lugar do menu lateral): cada grupo abre a lista das telas
  // dele; grupo de uma tela só vira link direto. Com um grupo aberto, passar o mouse em outro troca
  // a lista (como nos menus do Windows); Esc ou clique fora fecha; setas andam entre os itens.
  import Icone from './Icone.svelte';
  import IconeApp from './IconeApp.svelte';
  import { ICONE_DO_CAMINHO } from './iconesApp';

  type Item = { caminho: string; rotulo: string; icone: string; tecla?: string };
  type Grupo = { id: string; rotulo: string; itens: Item[] };

  // os ícones são a família dos dois programas (`./icones.ts`, F6-R07)
  let { grupos, ativo }: { grupos: Grupo[]; ativo: (caminho: string) => boolean } = $props();

  let aberto = $state<string | null>(null);
  let raiz: HTMLElement | undefined = $state();

  const grupoAtivo = (g: Grupo) => g.itens.some((i) => ativo(i.caminho));

  function alternar(id: string) {
    aberto = aberto === id ? null : id;
  }
  function fechar() {
    aberto = null;
  }
  function foraDoMenu(e: MouseEvent) {
    if (aberto && raiz && !raiz.contains(e.target as Node)) fechar();
  }
  function teclaNoMenu(e: KeyboardEvent) {
    if (!aberto) return;
    if (e.key === 'Escape') {
      e.preventDefault();
      const botao = raiz?.querySelector<HTMLButtonElement>(`[data-grupo="${aberto}"]`);
      fechar();
      botao?.focus();
      return;
    }
    if (e.key === 'ArrowDown' || e.key === 'ArrowUp') {
      e.preventDefault();
      const itens = [...(raiz?.querySelectorAll<HTMLAnchorElement>('[role=menuitem]') ?? [])];
      if (!itens.length) return;
      const i = itens.indexOf(document.activeElement as HTMLAnchorElement);
      const prox = e.key === 'ArrowDown' ? (i + 1) % itens.length : (i - 1 + itens.length) % itens.length;
      itens[i < 0 ? 0 : prox].focus();
    }
    if (e.key === 'ArrowRight' || e.key === 'ArrowLeft') {
      const comLista = grupos.filter((g) => g.itens.length > 1);
      const i = comLista.findIndex((g) => g.id === aberto);
      if (i < 0) return;
      e.preventDefault();
      const prox = comLista[(i + (e.key === 'ArrowRight' ? 1 : comLista.length - 1)) % comLista.length];
      aberto = prox.id;
    }
  }
</script>

<svelte:window onmousedown={foraDoMenu} onkeydown={teclaNoMenu} />

<nav bind:this={raiz} class="flex min-w-0 items-center gap-0.5" aria-label="Menu">
  {#each grupos as g (g.id)}
    {#if g.itens.length === 1}
      {@const i = g.itens[0]}
      <a href={'#' + i.caminho} title={i.tecla ? `${i.rotulo} (Alt+${i.tecla})` : i.rotulo}
        class="flex h-7 items-center rounded-[2px] px-2.5 t-texto whitespace-nowrap transition-colors
          {ativo(i.caminho) ? 'bg-acento-suave text-acento' : 'text-texto-2 hover:bg-superficie-2 hover:text-texto'}">
        {g.rotulo}
      </a>
    {:else}
      <div class="relative">
        <button type="button" data-grupo={g.id} aria-haspopup="menu" aria-expanded={aberto === g.id}
          class="flex h-7 items-center gap-1 rounded-[2px] px-2.5 t-texto whitespace-nowrap transition-colors
            {aberto === g.id ? 'bg-superficie-2 text-texto' : grupoAtivo(g) ? 'bg-acento-suave text-acento' : 'text-texto-2 hover:bg-superficie-2 hover:text-texto'}"
          onclick={() => alternar(g.id)}
          onmouseenter={() => { if (aberto && aberto !== g.id) aberto = g.id; }}>
          {g.rotulo}<Icone nome="seta-baixo" tamanho={11} />
        </button>
        {#if aberto === g.id}
          <div role="menu" aria-label={g.rotulo}
            class="absolute top-full left-0 z-40 mt-1 w-max min-w-56 rounded-[3px] border border-borda bg-superficie p-1 shadow-lg">
            {#each g.itens as i (i.caminho)}
              <a role="menuitem" href={'#' + i.caminho} onclick={fechar}
                class="flex h-8 items-center gap-2.5 rounded-[2px] px-2.5 t-texto outline-none
                  {ativo(i.caminho) ? 'bg-acento-suave text-texto' : 'text-texto-2 hover:bg-superficie-2 hover:text-texto focus:bg-superficie-2 focus:text-texto'}">
                <!-- F19-R03: a área com ícone próprio aparece com ele, na cor da área; as outras, com o ícone comum -->
                {#if ICONE_DO_CAMINHO[i.caminho]}<IconeApp nome={ICONE_DO_CAMINHO[i.caminho]} tamanho={22} />{:else}<Icone nome={i.icone} tamanho={15} />{/if}
                <span class="flex-1 whitespace-nowrap">{i.rotulo}</span>
                {#if i.tecla}<span class="kbd">Alt {i.tecla}</span>{/if}
              </a>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  {/each}
</nav>
