<script lang="ts">
  // Um item do checklist na tela da inspeção (F8-R04), feito para o dedo no celular: o texto (dá para
  // mudar), as três respostas em botões grandes, a observação, as fotos da câmera e as ações de
  // mudar de ordem e tirar o item. A foto é reduzida e guardada na hora (ver `servico.ts`).
  import type { FotoInspecao, ItemRespondido, Resposta } from '../../gerado/api';
  import { toast } from '$lib/toast.svelte';
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import { RESPOSTA } from '../../telas/equipamentos/comum';
  import { reduzirFoto, type ServicoInspecao } from './servico';

  let {
    item = $bindable(),
    numero,
    servico,
    fotos = $bindable({}),
    onsubir,
    ondescer,
    ontirar,
  }: {
    item: ItemRespondidoTela;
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
  const OPCOES = Object.entries(RESPOSTA) as [Resposta, [string, 'verde' | 'vermelho' | 'cinza']][];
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
  <div class="grid grid-cols-3 gap-2">
    {#each OPCOES as [r, [rotulo, cor]] (r)}
      <button class="btn min-h-11 justify-center {item.resposta === r ? CLASSE_ETIQUETA[cor] + ' font-semibold' : ''}" aria-pressed={item.resposta === r}
        data-responder={r} onclick={() => (item.resposta = r)}>{rotulo}</button>
    {/each}
  </div>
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
      {enviando ? 'Guardando a foto…' : 'Foto'}
      <input class="hidden" type="file" accept="image/*" capture="environment" multiple data-foto-do-item={numero}
        onchange={(e) => { anexar(e.currentTarget.files); e.currentTarget.value = ''; }} />
    </label>
    <span class="flex-1"></span>
    {#if onsubir}<button class="btn btn-fantasma min-h-11" aria-label="Subir o item" onclick={onsubir}>↑</button>{/if}
    {#if ondescer}<button class="btn btn-fantasma min-h-11" aria-label="Descer o item" onclick={ondescer}>↓</button>{/if}
    <button class="btn btn-fantasma min-h-11 text-perigo" onclick={ontirar}>Tirar</button>
  </div>
</li>
