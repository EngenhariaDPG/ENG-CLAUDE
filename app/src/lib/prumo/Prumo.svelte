<script lang="ts">
  // Prumo, o assistente do Eng (2.8, ADR 0016): tira dúvidas e opera o programa conversando.
  // A IA decide um passo por vez (`assistente_passo`); consultas rodam direto e o que grava ou
  // arquiva vira um cartão de confirmação. Cada resultado volta para a conversa.
  // O mesmo painel serve o Eng CRM e o Eng ERP (0.8, ADR 0044): os dois têm os comandos
  // `assistente_passo` e `assistente_executar`, e quem usa diz o nome, a apresentação e as sugestões.
  import { tick } from 'svelte';
  import { chamarCru } from '../canal';
  import { ir } from '../rota.svelte';
  import type { ExecucaoPrumo, MensagemPrumo, PassoPrumo } from '../tipos';
  import Icone from '../ui/Icone.svelte';
  import { alternarPrumo, prumo } from './estado.svelte';

  // flutuante: botão no canto da tela (só no painel); nos programas o botão fica na barra superior
  let {
    flutuante = false,
    programa = 'Eng CRM',
    apresentacao = 'Tiro dúvidas sobre o Eng CRM e faço coisas por você: cadastro e edito clientes, setores, campanhas, oportunidades e tarefas, procuro qualquer registro e abro a tela certa.',
    sugestoes = [
      'Como eu crio uma campanha?',
      'Liste os setores cadastrados',
      'Quais contas a receber estão vencidas?',
      'Cadastre a empresa Construtora Horizonte, de Juiz de Fora/MG',
    ],
    chave = 'eng-prumo',
  }: {
    flutuante?: boolean;
    /** O nome do programa, como aparece no painel. */
    programa?: string;
    /** O que o Prumo diz que sabe fazer, antes da primeira pergunta. */
    apresentacao?: string;
    /** Perguntas prontas para começar. */
    sugestoes?: string[];
    /** Onde a conversa fica guardada na janela (uma por programa). */
    chave?: string;
  } = $props();

  type Linha =
    | { tipo: 'usuario'; texto: string }
    | { tipo: 'prumo'; texto: string }
    | { tipo: 'resultado'; texto: string; titulo: string; ok: boolean }
    | { tipo: 'cartao'; passo: Extract<PassoPrumo, { tipo: 'acao' }>; estado: 'pendente' | 'feito' | 'cancelado' };

  const MAX_PASSOS = 6;
  let linhas = $state<Linha[]>(carregar());
  let texto = $state('');
  let pensando = $state(false);
  let lista: HTMLDivElement | undefined = $state();
  let campo: HTMLTextAreaElement | undefined = $state();

  function carregar(): Linha[] {
    try {
      return JSON.parse(sessionStorage.getItem(chave) ?? '[]');
    } catch {
      return [];
    }
  }
  $effect(() => {
    const l = JSON.stringify(linhas);
    try {
      sessionStorage.setItem(chave, l);
    } catch {
      /* sem armazenamento: a conversa vale só enquanto a janela estiver aberta */
    }
  });

  async function rolar() {
    await tick();
    lista?.scrollTo({ top: lista.scrollHeight, behavior: 'smooth' });
  }

  /** A conversa como a IA vê: o que o usuário disse, o que o Prumo disse e os resultados. */
  function historico(): MensagemPrumo[] {
    const h: MensagemPrumo[] = [];
    for (const l of linhas) {
      if (l.tipo === 'usuario') h.push({ papel: 'usuario', texto: l.texto });
      else if (l.tipo === 'prumo') h.push({ papel: 'prumo', texto: l.texto });
      else if (l.tipo === 'resultado') h.push({ papel: 'resultado', texto: `${l.titulo}: ${l.texto}` });
      else if (l.estado === 'cancelado') h.push({ papel: 'resultado', texto: `${l.passo.titulo}: o usuário cancelou, não foi feito` });
    }
    return h;
  }

  async function executar(p: Extract<PassoPrumo, { tipo: 'acao' }>) {
    try {
      const r = await chamarCru<ExecucaoPrumo>('assistente_executar', { acao: p.acao });
      linhas.push({ tipo: 'resultado', titulo: p.titulo, texto: r.texto, ok: true });
      if (r.tela) ir(r.tela);
    } catch (e) {
      const msg = (e as Error).message ?? String(e);
      linhas.push({ tipo: 'resultado', titulo: p.titulo, texto: `ERRO: ${msg}`, ok: false });
    }
    rolar();
  }

  async function rodar() {
    pensando = true;
    try {
      for (let i = 0; i < MAX_PASSOS; i++) {
        const p = await chamarCru<PassoPrumo>('assistente_passo', { historico: historico() });
        if (p.tipo === 'resposta') {
          linhas.push({ tipo: 'prumo', texto: p.texto });
          return;
        }
        linhas.push({ tipo: 'prumo', texto: p.texto });
        if (p.perigo === 'consulta') {
          await executar(p);
          continue;
        }
        linhas.push({ tipo: 'cartao', passo: p, estado: 'pendente' });
        return;
      }
      linhas.push({ tipo: 'prumo', texto: 'Parei aqui para não dar voltas. Quer que eu continue?' });
    } catch (e) {
      linhas.push({ tipo: 'prumo', texto: `Não consegui pensar agora: ${(e as Error).message ?? e}` });
    } finally {
      pensando = false;
      rolar();
    }
  }

  async function enviar(t = texto) {
    const msg = t.trim();
    if (!msg || pensando) return;
    texto = '';
    linhas.push({ tipo: 'usuario', texto: msg });
    rolar();
    await rodar();
    campo?.focus();
  }

  async function confirmar(l: Extract<Linha, { tipo: 'cartao' }>) {
    l.estado = 'feito';
    pensando = true;
    await executar(l.passo);
    await rodar();
  }
  function cancelar(l: Extract<Linha, { tipo: 'cartao' }>) {
    l.estado = 'cancelado';
    linhas.push({ tipo: 'prumo', texto: 'Tudo bem, não fiz.' });
    rolar();
  }
  function limpar() {
    linhas = [];
  }
  const pendente = $derived(linhas.some((l) => l.tipo === 'cartao' && l.estado === 'pendente'));

  function abrir() {
    alternarPrumo();
  }
  $effect(() => {
    if (prumo.aberto) rolar().then(() => campo?.focus());
  });
  function tecla(e: KeyboardEvent) {
    // Ctrl+J abre e fecha o Prumo em qualquer tela
    if ((e.ctrlKey || e.metaKey) && e.key.toLowerCase() === 'j') {
      e.preventDefault();
      abrir();
    }
  }

</script>

<svelte:window onkeydown={tecla} />

{#if prumo.aberto}
  <div class="prumo-painel fixed right-4 {flutuante ? 'bottom-9' : 'top-12'} z-40 flex w-[400px] max-w-[calc(100vw-2rem)] flex-col overflow-hidden rounded-[3px] border border-borda bg-superficie shadow-2xl" style="height: min(640px, calc(100vh - 6rem))" role="dialog" aria-label="Prumo, assistente do {programa}">
    <div class="flex items-center gap-2 border-b border-borda bg-barra px-3 py-2">
      <span class="grid h-7 w-7 place-items-center rounded-[2px] bg-acento/15 text-acento"><Icone nome="prumo" tamanho={17} /></span>
      <div class="min-w-0 flex-1 leading-tight">
        <div class="text-[13px] font-semibold">Prumo</div>
        <div class="text-[11px] text-texto-3">assistente do {programa} · IA deste computador</div>
      </div>
      {#if linhas.length}<button class="btn btn-fantasma btn-sm" onclick={limpar} title="Começar outra conversa">Limpar</button>{/if}
      <button class="btn btn-fantasma btn-sm" onclick={() => (prumo.aberto = false)} aria-label="Fechar"><Icone nome="fechar" tamanho={14} /></button>
    </div>

    <div bind:this={lista} class="min-h-0 flex-1 space-y-2.5 overflow-y-auto px-3 py-3">
      {#if !linhas.length}
        <div class="px-1 text-[13px] text-texto-2">
          <p>Oi! Eu sou o <b class="text-texto">Prumo</b>. {apresentacao}</p>
          <p class="mt-2 text-[12px] text-texto-3">Antes de gravar ou arquivar qualquer coisa eu mostro o que vou fazer e espero você confirmar.</p>
          <div class="mt-3 flex flex-col gap-1.5">
            {#each sugestoes as s (s)}
              <button class="rounded-[2px] border border-borda px-2.5 py-1.5 text-left text-[12px] text-texto-2 hover:border-acento hover:text-texto" onclick={() => enviar(s)}>{s}</button>
            {/each}
          </div>
        </div>
      {/if}
      {#each linhas as l, i (i)}
        {#if l.tipo === 'usuario'}
          <div class="ml-10 rounded-[3px] bg-acento/15 px-3 py-2 text-[13px] whitespace-pre-line text-texto">{l.texto}</div>
        {:else if l.tipo === 'prumo'}
          <div class="mr-6 flex gap-2">
            <span class="mt-0.5 shrink-0 text-acento"><Icone nome="prumo" tamanho={14} /></span>
            <div class="text-[13px] whitespace-pre-line text-texto">{l.texto}</div>
          </div>
        {:else if l.tipo === 'resultado'}
          <details class="ml-6 text-[11px] {l.ok ? 'text-texto-3' : 'text-perigo'}">
            <summary class="cursor-pointer select-none">{l.ok ? '✓' : '✕'} {l.titulo}</summary>
            <pre class="mt-1 max-h-40 overflow-auto rounded-[2px] bg-superficie-2 p-2 font-mono text-[10px] whitespace-pre-wrap">{l.texto}</pre>
          </details>
        {:else}
          {@const p = l.passo}
          <div class="ml-6 rounded-[3px] border {p.perigo === 'arquiva' ? 'border-perigo/50' : 'border-acento/50'} bg-superficie-2">
            <div class="border-b border-borda px-3 py-1.5 text-[12px] font-semibold {p.perigo === 'arquiva' ? 'text-perigo' : 'text-acento'}">{p.titulo}</div>
            <dl class="grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 px-3 py-2 text-[12px]">
              {#each p.resumo as [k, v] (k)}<dt class="text-texto-3">{k}</dt><dd class="min-w-0 break-words">{v}</dd>{/each}
              {#if !p.resumo.length}<dd class="col-span-2 text-texto-3">sem campos</dd>{/if}
            </dl>
            {#if l.estado === 'pendente'}
              <div class="flex justify-end gap-2 border-t border-borda px-3 py-2">
                <button class="btn btn-sm" onclick={() => cancelar(l)}>Cancelar</button>
                <button class="btn btn-sm {p.perigo === 'arquiva' ? 'btn-perigo' : 'btn-primario'}" onclick={() => confirmar(l)}>{p.perigo === 'arquiva' ? 'Arquivar' : 'Confirmar'}</button>
              </div>
            {:else}
              <div class="border-t border-borda px-3 py-1.5 text-[11px] {l.estado === 'feito' ? 'text-ok' : 'text-texto-3'}">{l.estado === 'feito' ? 'Confirmado' : 'Cancelado'}</div>
            {/if}
          </div>
        {/if}
      {/each}
      {#if pensando}
        <div class="flex items-center gap-2 text-[12px] text-texto-3"><span class="prumo-pendulo text-acento"><Icone nome="prumo" tamanho={14} /></span>pensando…</div>
      {/if}
    </div>

    <form class="flex items-end gap-2 border-t border-borda p-2" onsubmit={(e) => { e.preventDefault(); enviar(); }}>
      <textarea bind:this={campo} bind:value={texto} rows="2" class="input min-h-[2.5rem] flex-1 resize-none text-[13px]"
        placeholder={pendente ? 'Confirme ou cancele o cartão acima…' : 'Pergunte ou peça algo ao Prumo'}
        disabled={pensando || pendente}
        onkeydown={(e) => { if (e.key === 'Enter' && !e.shiftKey) { e.preventDefault(); enviar(); } }}></textarea>
      <button class="btn btn-primario h-10" type="submit" disabled={pensando || pendente || !texto.trim()} aria-label="Enviar"><Icone nome="enviar" tamanho={15} /></button>
    </form>
  </div>
{/if}

{#if flutuante && !prumo.aberto}
  <button class="prumo-botao fixed right-4 bottom-9 z-40 flex h-11 items-center gap-2 rounded-[3px] border border-acento/60 bg-barra pr-3.5 pl-2.5 text-[13px] font-semibold text-texto shadow-lg hover:border-acento"
    onclick={abrir} title="Prumo, o assistente do {programa} (Ctrl+J)">
    <span class="grid h-7 w-7 place-items-center rounded-[2px] bg-acento text-[#0d1216]"><Icone nome="prumo" tamanho={17} /></span>Prumo
  </button>
{/if}

<style>
  .prumo-pendulo {
    display: inline-block;
    transform-origin: 50% 0;
    animation: pendulo 1.4s ease-in-out infinite;
  }
  @keyframes pendulo {
    0%, 100% { transform: rotate(-14deg); }
    50% { transform: rotate(14deg); }
  }
</style>
