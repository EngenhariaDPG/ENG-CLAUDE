<script lang="ts">
  // O relatório montado com blocos (fase 11, F11-R03, F11-R04 e F11-R07): o tema (a cor principal e, em cada parte —
  // títulos, subtítulos e texto comum —, a fonte, o tamanho, a cor e o negrito) e o rodapé; os blocos de cima para baixo, cada um com o que ele pede, e as ações de subir, descer e tirar. O título,
  // o texto e o rodapé aceitam as variáveis `{equipamento}`, `{data}`… O bloco de imagens põe até três imagens lado a
  // lado (o logo da empresa, o do cliente ou uma da biblioteca), cada uma na altura escolhida.
  // Fase 16 (F16-R03): o Eng Campo usa o mesmo editor com os temas da cópia do ERP (`temas`); lá não há "Salvar como
  // meu tema" (o tema novo é guardado no ERP).
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../../../api';
  import type { Bloco, FontePdf, ImagemRelatorio, LayoutRelatorio, TemaGuardado } from '../../../gerado/api';
  import Campo from '$lib/ui/Campo.svelte';
  import { ALINHAMENTOS, BLOCOS, CHAVES, FONTES, mover, nomeDaOrigem, PARTES, rotuloDoBloco, TEMAS, tirar, VARIAVEIS, type TipoBloco } from './comum';

  let { relatorio = $bindable(), biblioteca, laudo = false, temas }: {
    relatorio: LayoutRelatorio;
    biblioteca: ImagemRelatorio[];
    /** o editor do laudo (F12-R02): oferece o bloco "Conclusão" */
    laudo?: boolean;
    /** F16-R03: os temas já carregados (o celular); sem eles, o editor pede ao ERP e oferece guardar tema */
    temas?: TemaGuardado[];
  } = $props();
  // os blocos que este editor oferece (a conclusão é só do laudo)
  const oferecidos = $derived(BLOCOS.filter((b) => laudo || !b.soLaudo));
  let novo = $state<TipoBloco>('texto');

  // [F11-R07] os temas do Denys, guardados com nome (os prontos vêm de `TEMAS`)
  let meus = $state<TemaGuardado[]>([]);
  let nomeNovo = $state<string | null>(null);
  onMount(() => {
    if (temas) meus = temas;
    else chamar('equipamento_tema_listar', {}).then((t) => (meus = t), tratarErro);
  });

  /** Aplica o tema escolhido (`pronto:Nome` ou `meu:id`): a cor principal e a letra de cada parte. */
  function escolherTema(valor: string) {
    const [origem, chave] = [valor.slice(0, valor.indexOf(':')), valor.slice(valor.indexOf(':') + 1)];
    if (origem === 'pronto') {
      const t = TEMAS.find((x) => x.nome === chave);
      if (t) Object.assign(relatorio, t.aplicar());
    } else {
      const t = meus.find((x) => String(x.id) === chave);
      if (t) Object.assign(relatorio, structuredClone($state.snapshot(t.dados)), { tema: t.nome });
    }
  }
  /** O valor do seletor para o tema atual (o nome guardado no relatório). */
  const temaAtual = $derived.by(() => {
    if (!relatorio.tema) return '';
    const meu = meus.find((t) => t.nome === relatorio.tema);
    if (meu) return `meu:${meu.id}`;
    return TEMAS.some((t) => t.nome === relatorio.tema) ? `pronto:${relatorio.tema}` : '';
  });
  /** Guarda as cores e as letras de agora como tema do Denys; o nome de um tema dele atualiza aquele tema. */
  async function salvarTema() {
    const nome = (nomeNovo ?? '').trim();
    if (!nome) return;
    const existente = meus.find((t) => t.nome.toLowerCase() === nome.toLowerCase());
    const dados = $state.snapshot({ cor: relatorio.cor, titulos: relatorio.titulos, subtitulos: relatorio.subtitulos, texto: relatorio.texto });
    const t = await executar('equipamento_tema_salvar', { id: existente?.id ?? null, nome, dados }, existente ? 'Tema atualizado' : 'Tema guardado');
    if (!t) return;
    meus = [...meus.filter((x) => x.id !== t.id), t].sort((a, b) => a.nome.localeCompare(b.nome));
    relatorio.tema = t.nome;
    nomeNovo = null;
  }
  /** Uma mudança numa parte: o tema deixa de ser o pronto e vira personalizado. */
  function mudar(f: () => void) {
    f();
    relatorio.tema = null;
  }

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
  <div class="space-y-2" data-tema>
    <div class="flex flex-wrap items-end gap-3">
      <Campo rotulo="Tema" dica="Um tema pronto ou um dos seus; a mudança numa parte vira personalizado">
        <select class="input w-64" value={temaAtual} onchange={(e) => escolherTema(e.currentTarget.value)} data-escolher-tema>
          <option value="" disabled>Personalizado</option>
          <optgroup label="Temas prontos">{#each TEMAS as t (t.nome)}<option value="pronto:{t.nome}">{t.nome}</option>{/each}</optgroup>
          {#if meus.length}<optgroup label="Meus temas">{#each meus as t (t.id)}<option value="meu:{t.id}">{t.nome}</option>{/each}</optgroup>{/if}
        </select>
      </Campo>
      <Campo rotulo="Cor principal" dica="Os filetes e as barras dos títulos dos blocos">
        <div class="flex items-center gap-2">
          <input type="color" class="h-8 w-12 cursor-pointer rounded-[2px] border border-borda" value={relatorio.cor} oninput={(e) => mudar(() => (relatorio.cor = e.currentTarget.value))} aria-label="Cor principal" data-cor-principal />
          <input class="input w-28" value={relatorio.cor} oninput={(e) => mudar(() => (relatorio.cor = e.currentTarget.value))} maxlength="7" aria-label="Cor principal em hexadecimal" />
        </div>
      </Campo>
      {#if temas}
        <!-- F16-R03: no celular, os temas vêm do ERP -->
      {:else if nomeNovo === null}
        <button class="btn" onclick={() => (nomeNovo = meus.some((t) => t.nome === relatorio.tema) ? (relatorio.tema ?? '') : '')} data-salvar-tema>Salvar como meu tema</button>
      {:else}
        <div class="flex items-center gap-2">
          <input class="input w-56" bind:value={nomeNovo} maxlength="60" placeholder="Nome do tema" aria-label="Nome do tema" data-nome-tema />
          <button class="btn btn-primario" disabled={!nomeNovo?.trim()} onclick={salvarTema} data-guardar-tema>
            {meus.some((t) => t.nome.toLowerCase() === (nomeNovo ?? '').trim().toLowerCase()) ? 'Atualizar o tema' : 'Guardar o tema'}
          </button>
          <button class="btn btn-fantasma" onclick={() => (nomeNovo = null)}>Cancelar</button>
        </div>
      {/if}
    </div>
    <div class="overflow-x-auto">
    <table class="tabela" data-partes>
      <thead><tr><th>Parte</th><th>Fonte</th><th>Tamanho</th><th>Cor</th><th>Negrito</th></tr></thead>
      <tbody>
        {#each PARTES as p (p.chave)}
          {@const l = relatorio[p.chave]}
          <tr data-parte={p.chave}>
            <td><span class="font-medium">{p.rotulo}</span><br /><span class="t-legenda text-texto-3">{p.explicacao}</span></td>
            <td><select class="input w-56" value={l.fonte} onchange={(e) => mudar(() => (l.fonte = e.currentTarget.value as FontePdf))} aria-label="Fonte dos {p.rotulo}" data-fonte>{#each FONTES as [v, r] (v)}<option value={v}>{r}</option>{/each}</select></td>
            <td><input class="input w-20" type="number" min={p.min} max={p.max} step="0.5" value={l.tamanho} oninput={(e) => mudar(() => (l.tamanho = Number(e.currentTarget.value)))} aria-label="Tamanho dos {p.rotulo}" data-tamanho /></td>
            <td><input type="color" class="h-8 w-12 cursor-pointer rounded-[2px] border border-borda" value={l.cor} oninput={(e) => mudar(() => (l.cor = e.currentTarget.value))} aria-label="Cor dos {p.rotulo}" data-cor-parte /></td>
            <td><input type="checkbox" checked={l.negrito} onchange={(e) => mudar(() => (l.negrito = e.currentTarget.checked))} aria-label="Negrito nos {p.rotulo}" /></td>
          </tr>
        {/each}
      </tbody>
    </table>
    </div>
    <Campo rotulo="Rodapé" dica="Vazio = o rodapé dos ajustes. Aceita {VARIAVEIS}">
      <input class="input w-full" value={relatorio.rodape ?? ''} oninput={(e) => (relatorio.rodape = e.currentTarget.value || null)} maxlength="400" data-rodape />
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
      {#if ['dados', 'checklist', 'pendencias', 'resumo_pendencias', 'fotos', 'texto', 'assinaturas', 'conclusao'].includes(b.bloco)}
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
          <label class="ml-auto flex items-center gap-1">Colunas <select class="input w-20" bind:value={b.colunas}>{#each [1, 2, 3] as n (n)}<option value={n}>{n}</option>{/each}</select></label>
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
        <label class="flex items-center gap-1 t-legenda">Por linha <select class="input w-20" bind:value={b.por_linha}>{#each [2, 3, 4] as n (n)}<option value={n}>{n}</option>{/each}</select></label>
      {:else if b.bloco === 'texto'}
        <textarea class="input min-h-20 w-full" bind:value={b.texto} maxlength="4000" placeholder="Texto (aceita {VARIAVEIS})" aria-label="Texto"></textarea>
      {:else if b.bloco === 'assinaturas'}
        <label class="flex items-center gap-1 t-legenda">Por linha <select class="input w-20" bind:value={b.colunas}>{#each [1, 2, 3] as n (n)}<option value={n}>{n}</option>{/each}</select></label>
      {/if}
    </div>
  {/each}

  <div class="flex flex-wrap items-center gap-2">
    <select class="input w-64" bind:value={novo} aria-label="Bloco novo" data-tipo-bloco-novo>
      {#each oferecidos as b (b.tipo)}<option value={b.tipo} title={b.explicacao}>{b.rotulo}</option>{/each}
    </select>
    <button class="btn" onclick={acrescentar} data-acrescentar-bloco>Acrescentar bloco</button>
    <span class="t-legenda text-texto-3">{BLOCOS.find((b) => b.tipo === novo)?.explicacao}</span>
  </div>
</div>
