<script lang="ts">
  // Um item do checklist na tela da inspeção (F8-R04), feito para o dedo no celular: o texto (dá para
  // mudar), as três respostas em botões grandes, a observação, as fotos da câmera e as ações de
  // mudar de ordem e tirar o item. A foto é reduzida e guardada na hora (ver `servico.ts`).
  // Fase 11 (F11-R05): a resposta segue o formato da pergunta. A medição tem o teclado de números e mostra a faixa
  // aceitável; o sim ou não e a lista são botões; o texto é uma caixa. Nesses formatos a conformidade sai do valor
  // (`formato.ts`), e "Não se aplica" fica sempre à mão. A referência da norma e a ajuda aparecem embaixo do texto.
  // Fase 18 (F18-R01): na resposta não conforme, quem resolve (o dono do equipamento ou a obra), com o padrão do modelo.
  import type { FotoInspecao, ItemRespondido, Resposta } from '../../gerado/api';
  import { toast } from '$lib/toast.svelte';
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import { RESPOSTA } from '../../telas/equipamentos/comum';
  import { reduzirFoto, type ServicoInspecao } from './servico';
  import { faixa, faltaFoto, respostaDoValor } from './formato';
  import EscolherResponsavel from './EscolherResponsavel.svelte';

  let {
    item = $bindable(),
    numero,
    servico,
    fotos = $bindable({}),
    onsubir,
    ondescer,
    ontirar,
    dono = '',
  }: {
    item: ItemRespondidoTela;
    /** o nome do dono do equipamento, no botão de quem resolve (F18-R01) */
    dono?: string;
    numero: number;
    servico: ServicoInspecao;
    /** as fotos já vistas: sha256 → endereço data: */
    fotos?: Record<string, string>;
    onsubir?: () => void;
    ondescer?: () => void;
    ontirar: () => void;
  } = $props();

  let enviando = $state(false);

  /** Tira ou escolhe as fotos, reduz e guarda. */
  async function anexar(lista: FileList | null) {
    if (!lista?.length) return;
    enviando = true;
    try {
      for (const arq of Array.from(lista)) {
        const conteudo = await reduzirFoto(arq);
        const f: FotoInspecao = await servico.guardarFoto('foto.jpg', conteudo);
        fotos[f.sha256] = conteudo;
        item.fotos = [...item.fotos, f];
      }
    } catch (e) {
      toast.erro(e instanceof Error ? e.message : String(e));
    } finally {
      enviando = false;
    }
  }
  // as três respostas da conformidade ("informado" é só dos outros formatos)
  const OPCOES = (Object.entries(RESPOSTA) as [Resposta, [string, 'verde' | 'vermelho' | 'cinza']][]).filter(([r]) => r !== 'informado');
  const formato = $derived(item.formato ?? 'conformidade');
  let comAjuda = $state(false);

  /** O valor escrito ou escolhido: a resposta sai dele (a medição fora da faixa é não conforme). */
  function responder(valor: string) {
    item.valor = valor || null;
    item.resposta = respostaDoValor(item, valor);
  }
  /** "Não se aplica" nos formatos com valor: limpa o valor. */
  function naoSeAplica() {
    item.valor = null;
    item.resposta = 'nao_se_aplica';
  }
  const ROTULO_SN: [string, string][] = [['sim', 'Sim'], ['nao', 'Não']];
</script>

<script module lang="ts">
  /** O item enquanto o RT responde (a resposta começa vazia). */
  export type ItemRespondidoTela = Omit<ItemRespondido, 'resposta'> & { resposta: Resposta | null };
</script>

<li class="t-cartao space-y-2" data-item={numero} data-resposta={item.resposta ?? ''}>
  <div class="flex items-start gap-2">
    <span class="pt-2 t-legenda font-semibold text-texto-3">{numero}.</span>
    <textarea class="input min-h-10 flex-1" rows="2" bind:value={item.texto} aria-label="O que verificar"></textarea>
  </div>
  {#if item.referencia || item.ajuda}
    <div class="flex flex-wrap items-center gap-2 pl-6 t-legenda text-texto-3">
      {#if item.referencia}<span data-referencia-item>{item.referencia}</span>{/if}
      {#if item.ajuda}<button class="underline" onclick={() => (comAjuda = !comAjuda)}>{comAjuda ? 'Esconder a ajuda' : 'Como verificar'}</button>{/if}
    </div>
    {#if comAjuda && item.ajuda}<p class="rounded-[2px] bg-superficie-2 p-2 t-legenda">{item.ajuda}</p>{/if}
  {/if}
  {#if formato === 'conformidade'}
    <div class="grid grid-cols-3 gap-2">
      {#each OPCOES as [r, [rotulo, cor]] (r)}
        <button class="btn min-h-11 justify-center {item.resposta === r ? CLASSE_ETIQUETA[cor] + ' font-semibold' : ''}" aria-pressed={item.resposta === r}
          data-responder={r} onclick={() => (item.resposta = r)}>{rotulo}</button>
      {/each}
    </div>
  {:else}
    <div class="space-y-2" data-formato-item={formato}>
      {#if formato === 'medicao'}
        <div class="flex items-center gap-2">
          <input class="input min-h-11 flex-1 text-lg" inputmode="decimal" value={item.valor ?? ''} oninput={(e) => responder(e.currentTarget.value)}
            placeholder="Valor medido" aria-label="Valor medido" data-valor />
          {#if item.unidade}<span class="t-texto font-medium">{item.unidade}</span>{/if}
        </div>
        {#if faixa(item)}<p class="t-legenda text-texto-2" data-faixa>Aceitável: {faixa(item)}</p>{/if}
      {:else if formato === 'sim_nao'}
        <div class="grid grid-cols-2 gap-2">
          {#each ROTULO_SN as [v, rotulo] (v)}
            <button class="btn min-h-11 justify-center" class:font-semibold={item.valor === v} aria-pressed={item.valor === v} data-valor-opcao={v}
              onclick={() => responder(v)}>{rotulo}</button>
          {/each}
        </div>
      {:else if formato === 'lista'}
        <div class="grid grid-cols-2 gap-2">
          {#each item.opcoes ?? [] as o (o)}
            <button class="btn min-h-11 justify-center" class:font-semibold={item.valor === o} aria-pressed={item.valor === o} data-valor-opcao={o}
              onclick={() => responder(o)}>{o}</button>
          {/each}
        </div>
      {:else}
        <textarea class="input min-h-10 w-full" rows="2" value={item.valor ?? ''} oninput={(e) => responder(e.currentTarget.value)} placeholder="Resposta"
          aria-label="Resposta" data-valor></textarea>
      {/if}
      <div class="flex items-center gap-2">
        {#if item.resposta && item.resposta !== 'nao_se_aplica'}
          <span class="rounded-[2px] px-2 py-1 t-legenda font-semibold {CLASSE_ETIQUETA[RESPOSTA[item.resposta][1]]}" data-resposta-calculada>{RESPOSTA[item.resposta][0]}</span>
        {/if}
        <span class="flex-1"></span>
        <button class="btn min-h-11 {item.resposta === 'nao_se_aplica' ? CLASSE_ETIQUETA.cinza + ' font-semibold' : ''}" aria-pressed={item.resposta === 'nao_se_aplica'}
          data-responder="nao_se_aplica" onclick={naoSeAplica}>Não se aplica</button>
      </div>
    </div>
  {/if}
  {#if item.resposta === 'nao_conforme'}<EscolherResponsavel bind:valor={item.responsavel} {dono} />{/if}
  <textarea class="input min-h-10 w-full" rows="2" placeholder={item.resposta === 'nao_conforme' ? 'O que está errado e o que pedir à construtora' : 'Observação (opcional)'}
    value={item.observacao ?? ''} oninput={(e) => (item.observacao = e.currentTarget.value || null)} aria-label="Observação"></textarea>
  {#if item.fotos.length}
    <div class="flex flex-wrap gap-2">
      {#each item.fotos as f, k (f.sha256 + k)}
        <div class="relative">
          {#if fotos[f.sha256]}<img class="h-20 w-20 rounded-[2px] border border-borda object-cover" src={fotos[f.sha256]} alt="Foto {k + 1} do item {numero}" />{/if}
          <button class="absolute top-0 right-0 bg-black/60 px-1 text-white" aria-label="Tirar a foto" onclick={() => (item.fotos = item.fotos.filter((_, j) => j !== k))}>✕</button>
        </div>
      {/each}
    </div>
  {/if}
  <div class="flex flex-wrap items-center gap-2">
    <label class="btn min-h-11 cursor-pointer">
      {enviando ? 'Guardando a foto…' : 'Foto'}{#if item.foto_obrigatoria}<span class="text-perigo"> *</span>{/if}
      <input class="hidden" type="file" accept="image/*" capture="environment" multiple data-foto-do-item={numero}
        onchange={(e) => { anexar(e.currentTarget.files); e.currentTarget.value = ''; }} />
    </label>
    {#if faltaFoto(item)}<span class="t-legenda text-perigo" data-falta-foto>Esta pergunta pede foto</span>{/if}
    <span class="flex-1"></span>
    {#if onsubir}<button class="btn btn-fantasma min-h-11" aria-label="Subir o item" onclick={onsubir}>↑</button>{/if}
    {#if ondescer}<button class="btn btn-fantasma min-h-11" aria-label="Descer o item" onclick={ondescer}>↓</button>{/if}
    <button class="btn btn-fantasma min-h-11 text-perigo" onclick={ontirar}>Tirar</button>
  </div>
</li>
