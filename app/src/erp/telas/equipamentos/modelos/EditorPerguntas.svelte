<script lang="ts">
  // As perguntas do modelo de checklist (fase 11, F11-R01 e F11-R02): o texto, o formato da resposta, a seção, a
  // referência da norma, a ajuda e a foto obrigatória; a medição com a unidade e a faixa aceitável, o sim ou não com a
  // resposta certa e a lista com as opções. Cada pergunta sobe, desce, copia e sai. A pergunta nova entra na seção da
  // última (o Denys escreve as perguntas de uma seção em sequência).
  // Fase 18 (F18-R02): cada pergunta diz de quem costuma ser a pendência (o dono do equipamento ou a obra).
  import type { Formato, ItemChecklistEquipamento, Responsavel } from '../../../gerado/api';
  import { copiar, FORMATOS, mover, perguntaNova, tirar } from './comum';

  let { itens = $bindable() }: { itens: ItemChecklistEquipamento[] } = $props();
  // a pergunta com a ajuda aberta (a ajuda é longa e fica escondida)
  let comAjuda = $state<number | null>(null);

  /** Troca o formato e limpa o que o novo formato não usa (o servidor também limpa). */
  function mudarFormato(i: ItemChecklistEquipamento, f: Formato) {
    i.formato = f;
    if (f !== 'medicao') Object.assign(i, { unidade: null, minimo: null, maximo: null });
    if (f !== 'lista') i.opcoes = [];
    if (f !== 'sim_nao') i.esperado = null;
    if (f === 'sim_nao') i.esperado = true;
  }
  /** O número do campo de faixa (vazio = sem limite). */
  const numeroOuNada = (v: string) => (v.trim() === '' ? null : Number(v.replace(',', '.')));
  const acrescentar = () => (itens = [...itens, perguntaNova(itens[itens.length - 1]?.secao ?? null)]);
  /** A seção muda: o subtítulo aparece quando a seção é diferente da pergunta de cima. */
  const secaoNova = (k: number) => !!itens[k].secao && itens[k].secao !== itens[k - 1]?.secao;
</script>

<div class="space-y-2" data-editor-perguntas>
  {#each itens as i, k (k)}
    {#if secaoNova(k)}<p class="pt-2 t-legenda font-semibold uppercase tracking-wide text-acento">{i.secao}</p>{/if}
    <div class="rounded-[2px] border border-borda p-3 space-y-2" data-pergunta={k}>
      <div class="flex flex-wrap items-center gap-2">
        <span class="w-6 t-legenda text-texto-3">{k + 1}.</span>
        <input class="input min-w-64 flex-1" bind:value={i.texto} maxlength="300" placeholder="O que verificar" aria-label="Texto da pergunta" data-texto />
        <select class="input w-40" value={i.formato ?? 'conformidade'} onchange={(e) => mudarFormato(i, e.currentTarget.value as Formato)} aria-label="Formato" data-formato>
          {#each FORMATOS as [v, r, dica] (v)}<option value={v} title={dica}>{r}</option>{/each}
        </select>
        <div class="flex gap-1">
          <button class="btn btn-fantasma" title="Subir" aria-label="Subir" disabled={k === 0} onclick={() => (itens = mover(itens, k, -1))}>↑</button>
          <button class="btn btn-fantasma" title="Descer" aria-label="Descer" disabled={k === itens.length - 1} onclick={() => (itens = mover(itens, k, 1))}>↓</button>
          <button class="btn btn-fantasma" onclick={() => (itens = copiar(itens, k, (c) => ({ ...c, id: '' })))}>Copiar</button>
          <button class="btn btn-fantasma text-perigo" disabled={itens.length === 1} onclick={() => (itens = tirar(itens, k))}>Tirar</button>
        </div>
      </div>
      <div class="flex flex-wrap items-center gap-2 pl-8">
        <input class="input w-48" value={i.secao ?? ''} oninput={(e) => (i.secao = e.currentTarget.value || null)} maxlength="80" placeholder="Seção (ex.: Elétrica)" aria-label="Seção" data-secao />
        <input class="input w-52" value={i.referencia ?? ''} oninput={(e) => (i.referencia = e.currentTarget.value || null)} maxlength="120" placeholder="Norma (ex.: NR-18)" aria-label="Referência da norma" data-referencia />
        {#if i.formato === 'medicao'}
          <input class="input w-24" value={i.unidade ?? ''} oninput={(e) => (i.unidade = e.currentTarget.value || null)} maxlength="12" placeholder="Unidade" aria-label="Unidade" data-unidade />
          <input class="input w-24" inputmode="decimal" value={i.minimo ?? ''} oninput={(e) => (i.minimo = numeroOuNada(e.currentTarget.value))} placeholder="Mínimo" aria-label="Mínimo aceitável" data-minimo />
          <input class="input w-24" inputmode="decimal" value={i.maximo ?? ''} oninput={(e) => (i.maximo = numeroOuNada(e.currentTarget.value))} placeholder="Máximo" aria-label="Máximo aceitável" data-maximo />
        {:else if i.formato === 'sim_nao'}
          <select class="input w-48" value={i.esperado === true ? 'sim' : i.esperado === false ? 'nao' : ''}
            onchange={(e) => (i.esperado = e.currentTarget.value === '' ? null : e.currentTarget.value === 'sim')} aria-label="Resposta certa" data-esperado>
            <option value="sim">A certa é "sim"</option>
            <option value="nao">A certa é "não"</option>
            <option value="">Só informa</option>
          </select>
        {:else if i.formato === 'lista'}
          <input class="input min-w-64 flex-1" value={(i.opcoes ?? []).join(', ')} placeholder="Opções separadas por vírgula" aria-label="Opções"
            oninput={(e) => (i.opcoes = e.currentTarget.value.split(',').map((o) => o.trim()).filter(Boolean))} data-opcoes />
        {/if}
        <label class="flex items-center gap-1 t-legenda text-texto-2"><input type="checkbox" bind:checked={i.foto_obrigatoria} data-foto-obrigatoria /> Foto obrigatória</label>
        <!-- F18-R02: de quem costuma ser a pendência desta pergunta (o padrão na inspeção) -->
        <label class="flex items-center gap-1 t-legenda text-texto-2">Pendência de
          <select class="input" value={i.responsavel ?? 'dono'} onchange={(e) => (i.responsavel = e.currentTarget.value as Responsavel)}
            aria-label="Pendência de" data-responsavel-padrao>
            <option value="dono">Dono do equipamento</option>
            <option value="obra">Obra</option>
          </select></label>
        <button class="btn btn-fantasma t-legenda" onclick={() => (comAjuda = comAjuda === k ? null : k)}>{i.ajuda ? 'Ajuda ✓' : 'Ajuda'}</button>
      </div>
      {#if comAjuda === k}
        <textarea class="input ml-8 min-h-16 w-[calc(100%-2rem)]" value={i.ajuda ?? ''} oninput={(e) => (i.ajuda = e.currentTarget.value || null)} maxlength="500"
          placeholder="Como medir, o que olhar (aparece no celular)" aria-label="Ajuda"></textarea>
      {/if}
    </div>
  {/each}
  <button class="btn" onclick={acrescentar} data-acrescentar-pergunta>Acrescentar pergunta</button>
</div>
