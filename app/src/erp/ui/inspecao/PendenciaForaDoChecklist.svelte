<script lang="ts" module>
  // Fase 14 (F14-R02): a pendência fora do checklist na tela da inspeção, a mesma no Eng ERP e no Eng Campo. O RT
  // escreve o que achou, escolhe a categoria (uma seção do checklist ou uma nova, escrita na hora) e põe a observação
  // e as fotos. Ela abre com a inspeção, como a de uma pergunta não conforme; a categoria vai antes do texto.
  import type { FotoInspecao, Responsavel } from '../../gerado/api';

  /** A pendência fora do checklist na tela: `nova` = a categoria é escrita na hora. */
  export interface ForaDoChecklistTela {
    texto: string;
    categoria: string | null;
    nova: boolean;
    observacao: string | null;
    fotos: FotoInspecao[];
    /** quem resolve (F18-R01; o rascunho antigo não tem: o dono do equipamento) */
    responsavel?: Responsavel;
  }
</script>

<script lang="ts">
  import { toast } from '$lib/toast.svelte';
  import { reduzirFoto, type ServicoInspecao } from './servico';
  import EscolherResponsavel from './EscolherResponsavel.svelte';

  let {
    pendencia = $bindable(),
    categorias,
    servico,
    fotos = $bindable({}),
    ontirar,
    dono = '',
  }: {
    pendencia: ForaDoChecklistTela;
    /** as seções do checklist desta inspeção */
    categorias: string[];
    servico: ServicoInspecao;
    /** as fotos já vistas: sha256 → endereço data: */
    fotos?: Record<string, string>;
    ontirar: () => void;
    /** o nome do dono do equipamento (F18-R01) */
    dono?: string;
  } = $props();

  let enviando = $state(false);
  /** o valor do seletor: '' = sem categoria; '+' = categoria nova */
  const escolha = $derived(pendencia.nova ? '+' : (pendencia.categoria ?? ''));
  function escolher(v: string) {
    pendencia.nova = v === '+';
    pendencia.categoria = v === '+' || v === '' ? null : v;
  }

  /** Tira ou escolhe as fotos, reduz e guarda. */
  async function anexar(lista: FileList | null) {
    if (!lista?.length) return;
    enviando = true;
    try {
      for (const arq of Array.from(lista)) {
        const conteudo = await reduzirFoto(arq);
        const f = await servico.guardarFoto('foto.jpg', conteudo);
        fotos[f.sha256] = conteudo;
        pendencia.fotos = [...pendencia.fotos, f];
      }
    } catch (e) {
      toast.erro(e instanceof Error ? e.message : String(e));
    } finally {
      enviando = false;
    }
  }
</script>

<div class="t-cartao space-y-2" data-fora-do-checklist>
  <div class="flex items-center gap-2">
    <select class="input min-w-0 flex-1" value={escolha} onchange={(e) => escolher(e.currentTarget.value)} aria-label="Categoria da pendência" data-categoria>
      <option value="">Sem categoria</option>
      {#each categorias as c (c)}<option value={c}>{c}</option>{/each}
      <option value="+">Nova categoria…</option>
    </select>
    <button class="btn btn-fantasma min-h-11 text-perigo" onclick={ontirar}>Tirar</button>
  </div>
  {#if pendencia.nova}
    <input class="input w-full" value={pendencia.categoria ?? ''} oninput={(e) => (pendencia.categoria = e.currentTarget.value || null)}
      maxlength="60" placeholder="Nome da categoria nova" aria-label="Nome da categoria nova" data-categoria-nova />
  {/if}
  <textarea class="input w-full" rows="2" bind:value={pendencia.texto} maxlength="240" placeholder="O que está pendente" aria-label="O que está pendente" data-texto-pendencia></textarea>
  <EscolherResponsavel bind:valor={pendencia.responsavel} {dono} />
  <textarea class="input w-full" rows="2" placeholder="Observação" value={pendencia.observacao ?? ''} oninput={(e) => (pendencia.observacao = e.currentTarget.value || null)}></textarea>
  <div class="flex flex-wrap gap-2">
    {#each pendencia.fotos as f (f.sha256)}{#if fotos[f.sha256]}<img class="h-16 w-16 rounded-[2px] object-cover" src={fotos[f.sha256]} alt="Foto da pendência" />{/if}{/each}
    <label class="btn min-h-11 cursor-pointer">{enviando ? 'Guardando…' : 'Foto'}<input class="hidden" type="file" accept="image/*" capture="environment" onchange={(e) => anexar(e.currentTarget.files)} /></label>
  </div>
</div>
