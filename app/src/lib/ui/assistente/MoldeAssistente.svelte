<script lang="ts">
  // O molde do assistente da primeira abertura (fase 7 do acabamento, F7-R05 e F7-R06,
  // docs/acabamento/fase-7.md), o mesmo nos dois programas:
  //
  //   ┌ marca + nome ─┬─ Passo 2 de 5 ──────────────────────────────┐
  //   │ 1 Empresa  ✓  │ Custo da hora                               │
  //   │ 2 Custo …  ›  │ uma linha do que o passo pede               │
  //   │ 3 Catálogo    │ [o conteúdo do passo]                       │
  //   │ …             │                                             │
  //   │ Pular o assis.│            [Voltar] [Pular este passo] [Próximo] │
  //   └───────────────┴─────────────────────────────────────────────┘
  //
  // "Próximo" chama `avancar` (o passo grava o que tem e devolve se pode seguir); no último passo o
  // botão vira "Concluir" e chama `onconcluir`. "Pular o assistente" chama `onpular`: o programa marca
  // a primeira abertura como feita e o assistente só volta pela engrenagem. Passo opcional (o e-mail e a
  // IA local do CRM) tem "Pular este passo".
  import type { Snippet } from 'svelte';
  import { ABERTURA, type Programa } from '../../abertura';

  type Passo = { id: string; rotulo: string; explicacao: string; opcional?: boolean };
  let {
    programa,
    passos,
    atual = $bindable(0),
    avancar,
    onpular,
    onconcluir,
    children,
  }: {
    /** De qual programa é (o nome e a marca do alto). */
    programa: Programa;
    /** Os passos, na ordem. */
    passos: Passo[];
    /** O passo aberto (0 = o primeiro). */
    atual?: number;
    /** Grava o passo aberto; `false` fica nele (um campo faltando, por exemplo). */
    avancar?: () => Promise<boolean>;
    /** Pula o assistente inteiro. */
    onpular: () => void;
    /** Terminou o último passo. */
    onconcluir: () => void;
    /** O conteúdo do passo aberto. */
    children: Snippet;
  } = $props();

  const marca = $derived(ABERTURA[programa]);
  const passo = $derived(passos[atual]);
  const ultimo = $derived(atual === passos.length - 1);
  let ocupado = $state(false);

  /** Grava o passo e vai ao seguinte (ou conclui no último). */
  async function proximo() {
    ocupado = true;
    try {
      if (avancar && !(await avancar())) return;
      if (ultimo) onconcluir();
      else atual += 1;
    } finally {
      ocupado = false;
    }
  }
  /** Passo opcional: segue sem gravar. */
  function pularPasso() {
    if (ultimo) onconcluir();
    else atual += 1;
  }
</script>

<div class="fixed inset-0 z-50 flex bg-fundo" role="dialog" aria-modal="true" aria-label="Assistente da primeira abertura" data-assistente>
  <aside class="flex w-64 shrink-0 flex-col border-r border-borda bg-superficie-2 p-5">
    <div class="mb-6 flex items-center gap-2">
      <img src={marca.icone} alt="" class="h-7 w-7" />
      <span class="t-cartao font-semibold">{marca.nome}</span>
    </div>
    <p class="mb-3 t-legenda text-texto-3">Vamos preparar o programa. Leva poucos minutos e tudo pode mudar depois na engrenagem.</p>
    <ol class="space-y-1" data-passos>
      {#each passos as p, i (p.id)}
        <li class="flex items-center gap-2 rounded-[2px] px-2 py-1.5 t-texto {i === atual ? 'bg-acento-suave font-medium text-acento' : i < atual ? 'text-texto-2' : 'text-texto-3'}"
          aria-current={i === atual ? 'step' : undefined}>
          <span class="flex h-5 w-5 shrink-0 items-center justify-center rounded-full border t-legenda {i < atual ? 'border-ok bg-ok text-sobre-cor' : 'border-borda-forte'}">{i < atual ? '✓' : i + 1}</span>
          {p.rotulo}{#if p.opcional}<span class="ml-auto t-legenda text-texto-3">opcional</span>{/if}
        </li>
      {/each}
    </ol>
    <div class="flex-1"></div>
    <button class="link self-start t-legenda" onclick={onpular} data-pular-assistente>Pular o assistente</button>
  </aside>

  <section class="flex min-w-0 flex-1 flex-col">
    <div class="min-h-0 flex-1 overflow-y-auto px-8 py-6">
      <div class="mx-auto max-w-3xl">
        <p class="t-legenda text-texto-3" data-numero-do-passo>Passo {atual + 1} de {passos.length}</p>
        <h1 class="t-pagina font-semibold">{passo.rotulo}</h1>
        <p class="mb-5 t-texto text-texto-2">{passo.explicacao}</p>
        {@render children()}
      </div>
    </div>
    <div class="flex items-center gap-2 border-t border-borda bg-superficie px-8 py-3">
      <div class="flex-1"></div>
      {#if atual > 0}<button class="btn" disabled={ocupado} onclick={() => (atual -= 1)}>Voltar</button>{/if}
      {#if passo.opcional}<button class="btn" disabled={ocupado} onclick={pularPasso}>Pular este passo</button>{/if}
      <button class="btn btn-primario" disabled={ocupado} onclick={proximo} data-proximo>{ocupado ? 'Gravando…' : ultimo ? 'Concluir' : 'Próximo'}</button>
    </div>
  </section>
</div>
