<script lang="ts">
  // A tela da inspeção (fase 8: F8-R04 e F8-R05), a mesma no Eng ERP e no Eng Campo (celular):
  //   1. as pendências abertas, cada uma com "Corrigido" ou "Ainda pendente", a nota e a foto nova;
  //   2. o checklist (o do equipamento ou, na primeira vez, o modelo do tipo): responder, anotar,
  //      fotografar, mudar de ordem, tirar e acrescentar itens;
  //   3. "Concluir a inspeção": registra (com um `uuid`, a sincronia não duplica) e o ERP gera o PDF.
  // O rascunho fica guardado neste aparelho enquanto a inspeção não termina (sair da tela não perde nada).
  import { onMount } from 'svelte';
  import type { ComecoInspecao, FotoInspecao, InspecaoCompleta, NovaInspecao, RespostaPendencia } from '../../gerado/api';
  import { data as dataBr, hojeISO } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import ItemInspecao, { type ItemRespondidoTela } from './ItemInspecao.svelte';
  import { novoUuid, reduzirFoto, type ServicoInspecao } from './servico';

  let { equipamento, servico, onconcluida }: { equipamento: number; servico: ServicoInspecao; onconcluida: (i: InspecaoCompleta) => void } = $props();

  /** O rascunho guardado no aparelho. */
  interface Rascunho {
    uuid: string;
    data: string;
    itens: ItemRespondidoTela[];
    pendencias: (RespostaPendencia & { respondida: boolean })[];
    observacoes: string;
  }
  const CHAVE = `eng-inspecao-rascunho-${equipamento}`;
  let comeco = $state<ComecoInspecao | null>(null);
  let r = $state<Rascunho | null>(null);
  let fotos = $state<Record<string, string>>({});
  let enviando = $state(false);

  onMount(async () => {
    try {
      comeco = await servico.comecar(equipamento);
      let guardado: Rascunho | null = null;
      try {
        guardado = JSON.parse(localStorage.getItem(CHAVE) ?? 'null');
      } catch {
        guardado = null;
      }
      r = guardado ?? {
        uuid: novoUuid(), data: hojeISO(), observacoes: '',
        itens: comeco.checklist.map((c) => ({ id: c.id, texto: c.texto, resposta: null, observacao: null, fotos: [] })),
        pendencias: comeco.pendencias.map((p) => ({ pendencia_id: p.id, corrigida: false, observacao: null, fotos: [], respondida: false })),
      };
      for (const f of [...r.itens.flatMap((i) => i.fotos), ...r.pendencias.flatMap((p) => p.fotos)]) {
        servico.verFoto(f).then((u) => (fotos[f.sha256] = u), () => {});
      }
    } catch (e) {
      toast.erro(e instanceof Error ? e.message : String(e));
    }
  });
  // guarda o rascunho a cada mudança
  $effect(() => {
    if (!r) return;
    const texto = JSON.stringify(r);
    try {
      localStorage.setItem(CHAVE, texto);
    } catch {
      /* sem armazenamento: o rascunho vive só na tela */
    }
  });

  function mover(k: number, d: -1 | 1) {
    if (!r) return;
    const l = [...r.itens];
    [l[k], l[k + d]] = [l[k + d], l[k]];
    r.itens = l;
  }
  const faltam = $derived(r ? r.itens.filter((i) => !i.resposta).length : 0);
  const textoDa = (id: number) => comeco?.pendencias.find((p) => p.id === id);

  async function fotoDaPendencia(k: number, lista: FileList | null) {
    if (!r || !lista?.length) return;
    for (const arq of Array.from(lista)) {
      const conteudo = await reduzirFoto(arq);
      const f: FotoInspecao = await servico.guardarFoto('foto.jpg', conteudo);
      fotos[f.sha256] = conteudo;
      r.pendencias[k].fotos = [...r.pendencias[k].fotos, f];
    }
  }

  async function concluir() {
    if (!r || faltam) return;
    enviando = true;
    try {
      const dados: NovaInspecao = {
        uuid: r.uuid, equipamento_id: equipamento, data: r.data, observacoes: r.observacoes || null,
        itens: r.itens.map((i) => ({ ...i, resposta: i.resposta! })),
        pendencias: r.pendencias.filter((p) => p.respondida).map(({ respondida: _, ...p }) => p),
      };
      const i = await servico.registrar(dados);
      try {
        localStorage.removeItem(CHAVE);
      } catch {
        /* nada a limpar */
      }
      toast.ok(`Inspeção ${i.resumo.codigo} registrada`);
      onconcluida(i);
    } catch (e) {
      toast.erro(e instanceof Error ? e.message : String(e));
    } finally {
      enviando = false;
    }
  }
</script>

{#if !comeco || !r}
  <Carregando />
{:else}
  <div class="mx-auto max-w-2xl space-y-4" data-fazer-inspecao>
    <div>
      <h1 class="t-pagina font-semibold">{comeco.equipamento.identificacao}</h1>
      <p class="t-legenda text-texto-2">{comeco.equipamento.obra_nome}{comeco.equipamento.construtora ? ` · ${comeco.equipamento.construtora}` : ''} · {comeco.equipamento.parceiro_nome}</p>
      <label class="mt-2 flex items-center gap-2 t-legenda">Data da inspeção <input class="input w-44" type="date" bind:value={r.data} /></label>
    </div>

    {#if r.pendencias.length}
      <section class="space-y-2" data-pendencias-abertas>
        <h2 class="font-semibold">Pendências abertas ({r.pendencias.length})</h2>
        {#each r.pendencias as p, k (p.pendencia_id)}
          {@const info = textoDa(p.pendencia_id)}
          <div class="t-cartao space-y-2" data-pendencia={p.pendencia_id}>
            <p class="t-texto font-medium">{info?.texto}</p>
            <p class="t-legenda text-texto-3">Aberta em {info ? dataBr(info.aberta_em) : ''}</p>
            <div class="grid grid-cols-2 gap-2">
              <button class="btn min-h-11 justify-center" class:font-semibold={p.respondida && p.corrigida} aria-pressed={p.respondida && p.corrigida}
                data-corrigido onclick={() => { p.respondida = true; p.corrigida = true; }}>Corrigido</button>
              <button class="btn min-h-11 justify-center" class:font-semibold={p.respondida && !p.corrigida} aria-pressed={p.respondida && !p.corrigida}
                data-ainda-pendente onclick={() => { p.respondida = true; p.corrigida = false; }}>Ainda pendente</button>
            </div>
            <textarea class="input w-full" rows="2" placeholder="Observação" value={p.observacao ?? ''} oninput={(e) => (p.observacao = e.currentTarget.value || null)}></textarea>
            <div class="flex flex-wrap gap-2">
              {#each p.fotos as f (f.sha256)}{#if fotos[f.sha256]}<img class="h-16 w-16 rounded-[2px] object-cover" src={fotos[f.sha256]} alt="Foto da pendência" />{/if}{/each}
              <label class="btn min-h-11 cursor-pointer">Foto nova<input class="hidden" type="file" accept="image/*" capture="environment" onchange={(e) => fotoDaPendencia(k, e.currentTarget.files)} /></label>
            </div>
          </div>
        {/each}
      </section>
    {/if}

    <section class="space-y-2">
      <h2 class="font-semibold">Checklist</h2>
      <ol class="space-y-2">
        {#each r.itens as _, k (r.itens[k].id + k)}
          <ItemInspecao bind:item={r.itens[k]} numero={k + 1} {servico} bind:fotos
            onsubir={k > 0 ? () => mover(k, -1) : undefined} ondescer={k < r.itens.length - 1 ? () => mover(k, 1) : undefined}
            ontirar={() => r && (r.itens = r.itens.filter((_, j) => j !== k))} />
        {/each}
      </ol>
      <button class="btn min-h-11 w-full justify-center" data-acrescentar-item
        onclick={() => r && (r.itens = [...r.itens, { id: '', texto: '', resposta: null, observacao: null, fotos: [] }])}>Acrescentar item</button>
    </section>

    <textarea class="input w-full" rows="3" placeholder="Observações gerais (vão no relatório)" bind:value={r.observacoes}></textarea>
    <button class="btn btn-primario min-h-12 w-full justify-center" disabled={!!faltam || enviando || !r.itens.length} data-concluir onclick={concluir}>
      {enviando ? 'Registrando…' : faltam ? `Faltam ${faltam} resposta(s)` : 'Concluir a inspeção'}
    </button>
  </div>
{/if}
