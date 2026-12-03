<script lang="ts">
  // Uma inspeção aberta na ficha do equipamento (F8-R08): cada item com a resposta, a observação e as
  // fotos (lidas do cofre), as pendências que abriram, continuaram ou fecharam nela e o botão do
  // relatório em PDF (o documento da locadora). "Arquivar" serve para a inspeção lançada por engano:
  // a arquivada não conta para o prazo. "Laudo técnico" abre o laudo da inspeção (fase 12).
  import { chamar, executar, tratarErro } from '../../api';
  import type { FotoInspecao, InspecaoCompleta, Pendencia } from '../../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import { RESPOSTA } from './comum';

  let { id = $bindable(null), onmudou }: { id?: number | null; onmudou: () => void } = $props();
  let aberta = $state(false);
  let i = $state<InspecaoCompleta | null>(null);
  // as fotos já lidas: sha256 → endereço data:
  let fotos = $state<Record<string, string>>({});

  $effect(() => {
    if (id == null) return;
    aberta = true;
    i = null;
    chamar('inspecao_ver', { id }).then((r) => {
      i = r;
      carregarFotos(r);
    }, tratarErro);
  });
  $effect(() => {
    if (!aberta) id = null;
  });

  /** Lê as fotos do cofre, uma a uma (as que faltarem ficam de fora). */
  async function carregarFotos(r: InspecaoCompleta) {
    const todas: FotoInspecao[] = r.itens.flatMap((x) => x.fotos);
    for (const f of todas) {
      if (fotos[f.sha256]) continue;
      try {
        fotos[f.sha256] = await chamar('inspecao_foto', { foto: f });
      } catch {
        /* a foto que sumiu do cofre não impede ver o resto */
      }
    }
  }
  async function arquivar() {
    if (!i) return;
    const r = await executar('inspecao_arquivar', { id: i.resumo.id, arquivar: !i.resumo.arquivada }, i.resumo.arquivada ? 'Inspeção de volta' : 'Inspeção arquivada: não conta para o prazo');
    if (r) {
      i = r;
      onmudou();
    }
  }
  const grupos = $derived<[string, Pendencia[]][]>(i ? [['Abriram nesta inspeção', i.pendencias_novas], ['Continuam', i.pendencias_continuam], ['Corrigidas nesta inspeção', i.pendencias_corrigidas]] : []);
</script>

<Modal bind:aberto={aberta} titulo={i ? `Inspeção ${i.resumo.codigo} · ${dataBr(i.resumo.data)}` : 'Inspeção'} largura="max-w-3xl">
  {#if !i}
    <Carregando />
  {:else}
    <div class="space-y-4" data-ver-inspecao>
      <p class="t-legenda text-texto-2">{i.resumo.obra_nome}{#if i.rt_nome} · RT {i.rt_nome}{#if i.rt_crea} (CREA {i.rt_crea}){/if}{/if} · feita {i.resumo.origem === 'celular' ? 'no celular' : 'no ERP'}
        {#if i.resumo.arquivada}<Badge texto="arquivada" tom="cinza" />{/if}</p>
      <ol class="space-y-3">
        {#each i.itens as item, k (item.id)}
          <li class="border-b border-borda pb-3">
            <div class="flex items-start justify-between gap-3">
              <span class="t-texto font-medium">{k + 1}. {item.texto}</span>
              <Badge texto={RESPOSTA[item.resposta][0]} tom={RESPOSTA[item.resposta][1]} />
            </div>
            {#if item.observacao}<p class="t-legenda text-texto-2">{item.observacao}</p>{/if}
            {#if item.fotos.length}
              <div class="mt-2 flex flex-wrap gap-2">
                {#each item.fotos as f (f.sha256)}
                  {#if fotos[f.sha256]}<img class="h-28 rounded-[2px] border border-borda object-cover" src={fotos[f.sha256]} alt="Foto do item {k + 1}" />{/if}
                {/each}
              </div>
            {/if}
          </li>
        {/each}
      </ol>
      {#each grupos.filter(([, l]) => l.length) as [titulo, lista] (titulo)}
        <div>
          <p class="t-legenda font-semibold text-texto-2">{titulo}</p>
          <ul class="t-legenda">{#each lista as p (p.id)}<li>• {p.texto} <span class="text-texto-3">(aberta em {dataBr(p.aberta_em)})</span></li>{/each}</ul>
        </div>
      {/each}
      {#if i.observacoes}<p class="t-texto">{i.observacoes}</p>{/if}
    </div>
  {/if}
  {#snippet rodape()}
    {#if i}
      <button class="btn btn-fantasma mr-auto" onclick={arquivar}>{i.resumo.arquivada ? 'Desarquivar' : 'Arquivar'}</button>
      {#if i.resumo.documento_id}<button class="btn" onclick={() => ir(`/documentos/${i?.resumo.documento_id}`)}>Abrir o relatório em PDF</button>{/if}
      <!-- fase 12 (F12-R01): o laudo técnico sai da inspeção -->
      {#if !i.resumo.arquivada}<button class="btn btn-primario" onclick={() => ir(`/equipamentos/inspecoes/${i?.resumo.id}/laudo`)} data-fazer-laudo>Laudo técnico</button>{/if}
    {/if}
  {/snippet}
</Modal>
