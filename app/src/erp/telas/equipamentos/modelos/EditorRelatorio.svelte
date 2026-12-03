<script lang="ts">
  // O relatório montado com blocos (fase 11, F11-R03 e F11-R04): a cor principal, a fonte, o tamanho da letra e o
  // rodapé; os blocos de cima para baixo, cada um com o que ele pede, e as ações de subir, descer e tirar. O título,
  // o texto e o rodapé aceitam as variáveis `{equipamento}`, `{data}`… O bloco de imagens põe até três imagens lado a
  // lado (o logo da empresa, o do cliente ou uma da biblioteca), cada uma na altura escolhida.
  import type { Bloco, ImagemRelatorio, LayoutRelatorio } from '../../../gerado/api';
  import Campo from '$lib/ui/Campo.svelte';
  import { ALINHAMENTOS, BLOCOS, CHAVES, FONTES, mover, nomeDaOrigem, rotuloDoBloco, tirar, VARIAVEIS, type TipoBloco } from './comum';

  let { relatorio = $bindable(), biblioteca }: { relatorio: LayoutRelatorio; biblioteca: ImagemRelatorio[] } = $props();
  let novo = $state<TipoBloco>('texto');

  /** As origens de imagem que a tela oferece: os dois logos e as imagens da biblioteca em uso. */
  const origens = $derived<[string, string][]>([
    ['logo_empresa', nomeDaOrigem('logo_empresa', [])],
    ['logo_cliente', nomeDaOrigem('logo_cliente', [])],
    ...biblioteca.filter((b) => !b.arquivada).map((b): [string, string] => [`biblioteca:${b.id}`, b.nome]),
  ]);
  const acrescentar = () => (relatorio.blocos = [...relatorio.blocos, BLOCOS.find((b) => b.tipo === novo)!.novo()]);
  /** O título opcional dos blocos (vazio = sem título). */
  const titulo = (b: Bloco) => ('titulo' in b ? (b.titulo ?? '') : '');
  function mudarTitulo(b: Bloco, v: string) {
    if ('titulo' in b) (b as { titulo?: string | null }).titulo = v || null;
  }
  /** Liga ou desliga um dado no bloco de dados (o ligado entra no fim: a ordem é a do clique). */
  function alternarChave(b: Extract<Bloco, { bloco: 'dados' }>, chave: string) {
    b.chaves = b.chaves.includes(chave) ? b.chaves.filter((c) => c !== chave) : [...b.chaves, chave];
  }
</script>

<div class="space-y-3" data-editor-relatorio>
  <div class="grade-form">
    <Campo rotulo="Cor principal" dica="Os títulos dos blocos e os filetes">
      <div class="flex items-center gap-2">
        <input type="color" class="h-8 w-12 cursor-pointer rounded-[2px] border border-borda" bind:value={relatorio.cor} aria-label="Cor principal" data-cor />
        <input class="input w-28" bind:value={relatorio.cor} maxlength="7" aria-label="Cor em hexadecimal" />
      </div>
    </Campo>
    <Campo rotulo="Fonte">
      <select class="input" bind:value={relatorio.fonte} data-fonte>{#each FONTES as [v, r] (v)}<option value={v}>{r}</option>{/each}</select>
    </Campo>
    <Campo rotulo="Tamanho da letra" dica="De 8 a 12 pontos">
      <input class="input w-24" type="number" min="8" max="12" step="0.5" bind:value={relatorio.tamanho} data-tamanho />
    </Campo>
    <Campo rotulo="Rodapé" classe="inteiro" dica="Vazio = o rodapé dos ajustes. Aceita {VARIAVEIS}">
      <input class="input" value={relatorio.rodape ?? ''} oninput={(e) => (relatorio.rodape = e.currentTarget.value || null)} maxlength="400" data-rodape />
    </Campo>
  </div>

  {#each relatorio.blocos as b, k (k)}
    <div class="rounded-[2px] border border-borda p-3 space-y-2" data-bloco={b.bloco}>
      <div class="flex items-center gap-2">
        <span class="w-6 t-legenda text-texto-3">{k + 1}.</span>
        <span class="flex-1 font-medium">{rotuloDoBloco(b.bloco)}</span>
        <button class="btn btn-fantasma" title="Subir" aria-label="Subir bloco" disabled={k === 0} onclick={() => (relatorio.blocos = mover(relatorio.blocos, k, -1))}>↑</button>
        <button class="btn btn-fantasma" title="Descer" aria-label="Descer bloco" disabled={k === relatorio.blocos.length - 1} onclick={() => (relatorio.blocos = mover(relatorio.blocos, k, 1))}>↓</button>
        <button class="btn btn-fantasma text-perigo" disabled={relatorio.blocos.length === 1} onclick={() => (relatorio.blocos = tirar(relatorio.blocos, k))}>Tirar</button>
      </div>
      {#if ['dados', 'checklist', 'pendencias', 'fotos', 'texto', 'assinaturas'].includes(b.bloco)}
        <input class="input w-full" value={titulo(b)} oninput={(e) => mudarTitulo(b, e.currentTarget.value)} maxlength="120" placeholder="Título do bloco (vazio = sem título)" aria-label="Título do bloco" />
      {/if}
      {#if b.bloco === 'cabecalho'}
        <div class="flex flex-wrap gap-2">
          <select class="input w-64" value={b.imagem ?? ''} onchange={(e) => (b.imagem = e.currentTarget.value || null)} aria-label="Imagem do cabeçalho">
            <option value="">Sem imagem</option>{#each origens as [v, r] (v)}<option value={v}>{r}</option>{/each}
          </select>
          <input class="input min-w-56 flex-1" bind:value={b.titulo} maxlength="200" placeholder="Título" aria-label="Título do cabeçalho" />
          <input class="input min-w-56 flex-1" value={b.subtitulo ?? ''} oninput={(e) => (b.subtitulo = e.currentTarget.value || null)} maxlength="200" placeholder="Linha de baixo" aria-label="Linha de baixo" />
        </div>
      {:else if b.bloco === 'imagens'}
        {#each b.imagens as img, j (j)}
          <div class="flex flex-wrap items-center gap-2" data-imagem-do-bloco={j}>
            <select class="input w-64" bind:value={img.origem} aria-label="Imagem">{#each origens as [v, r] (v)}<option value={v}>{r}</option>{/each}</select>
            <label class="flex items-center gap-1 t-legenda">Altura <input class="input w-20" type="number" min="16" max="160" bind:value={img.altura} /> pt</label>
            <button class="btn btn-fantasma text-perigo" disabled={b.imagens.length === 1} onclick={() => (b.imagens = tirar(b.imagens, j))}>Tirar</button>
          </div>
        {/each}
        <div class="flex flex-wrap items-center gap-2">
          {#if b.imagens.length < 3}<button class="btn" onclick={() => (b.imagens = [...b.imagens, { origem: 'logo_cliente', altura: 40 }])}>Acrescentar imagem</button>{/if}
          <select class="input w-48" bind:value={b.alinhamento} aria-label="Alinhamento">{#each ALINHAMENTOS as [v, r] (v)}<option value={v}>{r}</option>{/each}</select>
        </div>
      {:else if b.bloco === 'titulo'}
        <div class="flex flex-wrap gap-2">
          <input class="input min-w-64 flex-1" bind:value={b.texto} maxlength="200" aria-label="Texto do título" title={VARIAVEIS} />
          <input class="input w-20" type="number" min="9" max="28" bind:value={b.tamanho} aria-label="Tamanho" />
          <select class="input w-40" bind:value={b.alinhamento} aria-label="Alinhamento">{#each ALINHAMENTOS.slice(0, 3) as [v, r] (v)}<option value={v}>{r}</option>{/each}</select>
        </div>
      {:else if b.bloco === 'dados'}
        <div class="flex flex-wrap items-center gap-x-3 gap-y-1" data-chaves>
          {#each CHAVES as [c, r] (c)}
            <label class="flex items-center gap-1 t-legenda"><input type="checkbox" checked={b.chaves.includes(c)} onchange={() => alternarChave(b, c)} /> {r}</label>
          {/each}
        </div>
        <div class="flex items-center gap-2 t-legenda text-texto-2">
          <span>{b.chaves.length ? `Na ordem: ${b.chaves.map((c) => CHAVES.find(([k]) => k === c)?.[1]).join(' · ')}` : 'Nenhum marcado: todos os dados da inspeção'}</span>
          <label class="ml-auto flex items-center gap-1">Colunas <select class="input w-16" bind:value={b.colunas}>{#each [1, 2, 3] as n (n)}<option value={n}>{n}</option>{/each}</select></label>
        </div>
      {:else if b.bloco === 'checklist'}
        <div class="flex flex-wrap gap-x-4 gap-y-1 t-legenda">
          <label class="flex items-center gap-1"><input type="checkbox" bind:checked={b.por_secao} /> Agrupar pelas seções</label>
          <label class="flex items-center gap-1"><input type="checkbox" bind:checked={b.referencia} /> Referência da norma</label>
          <label class="flex items-center gap-1"><input type="checkbox" bind:checked={b.observacao} /> Observação</label>
          <label class="flex items-center gap-1"><input type="checkbox" bind:checked={b.fotos} /> Fotos abaixo da pergunta</label>
          <label class="flex items-center gap-1"><input type="checkbox" bind:checked={b.resumo} /> Contagem no alto</label>
        </div>
      {:else if b.bloco === 'fotos'}
        <label class="flex items-center gap-1 t-legenda">Por linha <select class="input w-16" bind:value={b.por_linha}>{#each [2, 3, 4] as n (n)}<option value={n}>{n}</option>{/each}</select></label>
      {:else if b.bloco === 'texto'}
        <textarea class="input min-h-20 w-full" bind:value={b.texto} maxlength="4000" placeholder="Texto (aceita {VARIAVEIS})" aria-label="Texto"></textarea>
      {:else if b.bloco === 'assinaturas'}
        <label class="flex items-center gap-1 t-legenda">Por linha <select class="input w-16" bind:value={b.colunas}>{#each [1, 2, 3] as n (n)}<option value={n}>{n}</option>{/each}</select></label>
      {/if}
    </div>
  {/each}

  <div class="flex flex-wrap items-center gap-2">
    <select class="input w-64" bind:value={novo} aria-label="Bloco novo" data-tipo-bloco-novo>
      {#each BLOCOS as b (b.tipo)}<option value={b.tipo} title={b.explicacao}>{b.rotulo} — {b.explicacao}</option>{/each}
    </select>
    <button class="btn" onclick={acrescentar} data-acrescentar-bloco>Acrescentar bloco</button>
  </div>
</div>
