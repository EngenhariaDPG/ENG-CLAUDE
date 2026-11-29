<script lang="ts">
  // Os itens de uma opção do orçamento: cada linha com quantidade, o custo (pela composição), o preço
  // sugerido (margem e impostos) e o preço que vale (vazio = o sugerido). Abrir a linha mostra o
  // escopo, a ART, a recorrência e a composição de custo (com o valor da hora congelado).
  import { chamar, tratarErro } from '../../api';
  import type { OpcaoOrcamento, ResumoServico, TotaisOpcao } from '../../gerado/api';
  import { moeda } from '$lib/formato';
  import CampoValor from '$lib/ui/CampoValor.svelte';
  import { TIPOS_CUSTO } from '../servico';
  import { itemAvulso } from './comum';
  import SugerirItens from './SugerirItens.svelte';
  import BuscarSinapi from '../../ui/BuscarSinapi.svelte';
  // [F10-R07] o item cujo custo recebe a linha do SINAPI
  let sinapiPara = $state<number | null>(null);
  let sinapiAberto = $state(false);

  let {
    opcao = $bindable(),
    totais,
    editavel,
    servicos,
  }: { opcao: OpcaoOrcamento; totais: TotaisOpcao | null; editavel: boolean; servicos: ResumoServico[] } = $props();

  let aberto = $state<number | null>(null);
  let escolhido = $state('');
  let sugerindo = $state(false);

  /** Traz o serviço do catálogo como item novo (composição com a hora de hoje congelada). */
  async function doCatalogo() {
    if (!escolhido) return;
    try {
      opcao.itens.push(await chamar('orcamento_item_do_catalogo', { servico_id: Number(escolhido) }));
      escolhido = '';
    } catch (e) {
      tratarErro(e);
    }
  }
  function avulso() {
    opcao.itens.push(itemAvulso());
    aberto = opcao.itens.length - 1;
  }
</script>

<div class="overflow-x-auto">
  <table class="tabela min-w-[860px]">
    <thead>
      <tr><th></th><th>Serviço</th><th class="w-20 text-right">Qtd.</th><th class="w-24">Un.</th><th class="text-right">Custo un.</th><th class="text-right">Sugerido</th><th class="w-36 text-right">Preço un.</th><th class="text-right">Total</th><th></th></tr>
    </thead>
    <tbody>
      {#each opcao.itens as item, i (i)}
        {@const t = totais?.itens[i]}
        <tr>
          <td class="w-6"><button type="button" class="btn btn-fantasma btn-sm" title="Detalhes e custo" onclick={() => (aberto = aberto === i ? null : i)}>{aberto === i ? '▾' : '▸'}</button></td>
          <td><input class="input" bind:value={item.descricao} disabled={!editavel} aria-label="Descrição do item" /></td>
          <td><input class="input num text-right" inputmode="decimal" bind:value={item.quantidade} disabled={!editavel} aria-label="Quantidade" /></td>
          <td><input class="input" bind:value={item.unidade} disabled={!editavel} aria-label="Unidade" /></td>
          <td class="num text-right t-legenda text-texto-2">{moeda(t?.custo_unitario)}</td>
          <td class="num text-right t-legenda text-texto-2">{moeda(t?.preco_sugerido)}</td>
          <td>
            {#if editavel}<CampoValor bind:valor={item.preco_unitario} placeholder={t ? Number(t.preco_sugerido).toLocaleString('pt-BR', { minimumFractionDigits: 2 }) : '0,00'} erro={!!t?.abaixo_do_minimo} />
            {:else}<div class="num text-right">{moeda(t?.preco_unitario)}</div>{/if}
          </td>
          <td class="num text-right font-medium {t?.abaixo_do_minimo ? 'text-perigo' : ''}" title={t?.abaixo_do_minimo ? `Abaixo do mínimo (${moeda(t.preco_minimo)}): dá prejuízo` : ''}>{moeda(t?.preco_total)}</td>
          <td>{#if editavel}<button type="button" class="btn btn-fantasma btn-sm" title="Tirar o item" onclick={() => opcao.itens.splice(i, 1)}>×</button>{/if}</td>
        </tr>
        {#if aberto === i}
          <tr>
            <td></td>
            <td colspan="8" class="bg-superficie-2">
              <div class="space-y-2 py-1">
                <textarea class="input" rows="2" placeholder="Escopo detalhado (vai na proposta)" bind:value={item.detalhe} disabled={!editavel}></textarea>
                <div class="flex flex-wrap gap-4 t-legenda">
                  <label class="flex items-center gap-1"><input type="checkbox" bind:checked={item.exige_art} disabled={!editavel} /> Exige ART</label>
                  <label class="flex items-center gap-1"><input type="checkbox" bind:checked={item.recorrente} disabled={!editavel} /> Recorrente</label>
                  {#if t}<span class="text-texto-3">Preço mínimo (sem lucro): {moeda(t.preco_minimo)}</span>{/if}
                </div>
                <div class="t-legenda font-medium tracking-wide text-texto-3 uppercase">Custo de uma unidade</div>
                {#each item.composicao as l, j (j)}
                  <div class="grid grid-cols-[120px_1fr_70px_130px_auto] items-center gap-2">
                    <select class="input" bind:value={l.tipo} disabled={!editavel} aria-label="Tipo de custo">{#each Object.entries(TIPOS_CUSTO) as [v, r] (v)}<option value={v}>{r}</option>{/each}</select>
                    <input class="input" bind:value={l.descricao} disabled={!editavel} aria-label="Descrição do custo" />
                    <input class="input num text-right" inputmode="decimal" bind:value={l.quantidade} disabled={!editavel} aria-label="Quantidade do custo" />
                    <CampoValor bind:valor={l.custo_unitario} />
                    {#if editavel}<button type="button" class="btn btn-fantasma btn-sm" onclick={() => item.composicao.splice(j, 1)}>×</button>{/if}
                  </div>
                {/each}
                {#if editavel}
                  <button type="button" class="btn btn-sm" onclick={() => item.composicao.push({ tipo: 'outro', descricao: '', quantidade: '1', unidade: null, custo_unitario: '0', custo_hora_id: null })}>+ Linha de custo</button>
                  <button type="button" class="btn btn-sm" onclick={() => { sinapiPara = i; sinapiAberto = true; }}>Buscar no SINAPI</button>
                {/if}
              </div>
            </td>
          </tr>
        {/if}
      {/each}
    </tbody>
  </table>
</div>
{#if editavel}
  <div class="flex flex-wrap items-center gap-2 border-t border-borda p-3">
    <select class="input w-80" bind:value={escolhido} aria-label="Serviço do catálogo">
      <option value="">Escolha um serviço do catálogo…</option>
      {#each servicos as s (s.id)}<option value={String(s.id)}>{s.codigo ? `${s.codigo} · ` : ''}{s.nome}</option>{/each}
    </select>
    <button type="button" class="btn" disabled={!escolhido} onclick={doCatalogo}>+ Do catálogo</button>
    <button type="button" class="btn btn-fantasma" onclick={avulso}>+ Item avulso</button>
    <button type="button" class="btn btn-fantasma ml-auto" onclick={() => (sugerindo = true)}>Sugerir pelo pedido…</button>
  </div>
  <SugerirItens bind:aberto={sugerindo} onadicionar={(l) => opcao.itens.push(...l)} />
{/if}

<BuscarSinapi bind:aberto={sinapiAberto} onescolher={(l) => { if (sinapiPara !== null) opcao.itens[sinapiPara]?.composicao.push(l); }} />
