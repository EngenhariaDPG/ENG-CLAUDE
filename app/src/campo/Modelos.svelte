<script lang="ts">
  // Os modelos de checklist no celular (fase 16, F16-R03): os do ERP e os criados aqui, pelo nome. "Modelo novo" começa
  // do zero ou de um dos modelos prontos do ERP. O que foi criado ou corrigido no celular espera a importação no ERP.
  import { campo } from './nucleo.svelte';
  import { doCelular, modelosDaLista } from './modelos';
  import { ir } from './navegacao.svelte';
  import { nomeDoPronto, PRONTOS } from './prontos';

  const lista = $derived(modelosDaLista(campo.dados));
  // os modelos com correção esperando o ERP
  const corrigidos = $derived(new Set(campo.mudancas.flatMap((m) => (m.mudanca.tipo === 'modelo_editado' ? [m.mudanca.dados.modelo] : []))));
  let pronto = $state('');
</script>

<section class="space-y-3" data-modelos>
  <div class="t-cartao space-y-2">
    <button class="btn btn-primario min-h-11 w-full justify-center" onclick={() => ir({ nome: 'modelo', id: null })} data-modelo-novo>Modelo novo, do zero</button>
    <div class="flex gap-2">
      <select class="input min-w-0 flex-1" bind:value={pronto} aria-label="Modelo pronto" data-escolher-pronto>
        <option value="" disabled>De um modelo pronto…</option>
        {#each PRONTOS as p (p.chave)}<option value={p.chave}>{nomeDoPronto(p)}</option>{/each}
      </select>
      <button class="btn min-h-11" disabled={!pronto} onclick={() => ir({ nome: 'modelo', id: null, pronto })} data-usar-pronto>Usar</button>
    </div>
  </div>
  {#each lista as m (m.id)}
    <button class="t-cartao flex w-full items-center justify-between gap-2 text-left" onclick={() => ir({ nome: 'modelo', id: m.id })} data-modelo={m.id}>
      <span>
        <span class="block t-texto font-semibold">{m.dados.nome}</span>
        <span class="t-legenda text-texto-3">{m.dados.itens.length} pergunta(s) · {m.tipos} tipo(s){m.dados.norma ? ` · ${m.dados.norma}` : ''}</span>
      </span>
      {#if doCelular(campo.dados, m.id)}<span class="t-legenda text-alerta">novo, a enviar</span>
      {:else if corrigidos.has(m.id)}<span class="t-legenda text-alerta">corrigido, a enviar</span>{/if}
    </button>
  {/each}
  {#if !lista.length}<p class="t-legenda text-texto-3">Nenhum modelo ainda. Os modelos do ERP aparecem aqui depois de parear.</p>{/if}
</section>
