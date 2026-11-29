<script lang="ts">
  // "Buscar no SINAPI" (fase 10, F10-R07): acha o insumo ou a composição pelo código ou pela descrição, no mês mais
  // novo importado, com a UF e a desoneração escolhidas (lembradas neste computador), e devolve a linha da composição
  // pronta: o código, a descrição, a unidade, o preço SINAPI e o mês de referência no texto da linha.
  import { chamar, tratarErro } from '../api';
  import type { BuscaSinapi, ItemComposicao, PrecoSinapi } from '../gerado/api';
  import { moeda } from '$lib/formato';
  import Modal from '$lib/ui/Modal.svelte';

  let { aberto = $bindable(false), onescolher }: { aberto?: boolean; onescolher: (linha: ItemComposicao) => void } = $props();

  const UFS = ['AC', 'AL', 'AM', 'AP', 'BA', 'CE', 'DF', 'ES', 'GO', 'MA', 'MG', 'MS', 'MT', 'PA', 'PB', 'PE', 'PI', 'PR', 'RJ', 'RN', 'RO', 'RR', 'RS', 'SC', 'SE', 'SP', 'TO'];
  /** A UF e a desoneração da última busca (só conveniência deste computador). */
  function lembrado(): { uf: string; desonerado: boolean } {
    try {
      const v = JSON.parse(localStorage.getItem('eng-erp-sinapi') ?? '{}');
      return { uf: UFS.includes(v.uf) ? v.uf : 'MG', desonerado: !!v.desonerado };
    } catch {
      return { uf: 'MG', desonerado: false };
    }
  }
  const inicio = lembrado();
  let texto = $state('');
  let uf = $state(inicio.uf);
  let desonerado = $state(inicio.desonerado);
  let tipo = $state('');
  let r = $state<BuscaSinapi | null>(null);
  let buscando = $state(false);

  async function buscar() {
    try {
      localStorage.setItem('eng-erp-sinapi', JSON.stringify({ uf, desonerado }));
    } catch {
      /* sem armazenamento: só não lembra */
    }
    buscando = true;
    try {
      r = await chamar('sinapi_buscar', { texto, uf, desonerado, tipo: tipo || null });
    } catch (e) {
      tratarErro(e);
    } finally {
      buscando = false;
    }
  }
  /** "10/2026" a partir de "2026-10-01". */
  const mesBr = (m: string | null | undefined) => (m ? `${m.slice(5, 7)}/${m.slice(0, 4)}` : '');

  function usar(p: PrecoSinapi) {
    const ref = `${mesBr(r?.mes)}, ${uf}${desonerado ? ', desonerado' : ''}`;
    onescolher({
      tipo: p.tipo === 'insumo' ? 'material' : 'outro',
      descricao: `SINAPI ${p.codigo} — ${p.descricao}`.slice(0, 230) + ` (ref. ${ref})`,
      quantidade: '1',
      unidade: p.unidade ? p.unidade.toLowerCase() : null,
      custo_unitario: p.preco ?? '0',
      custo_hora_id: null,
    });
    aberto = false;
  }
</script>

<Modal bind:aberto titulo="Buscar no SINAPI" largura="max-w-3xl">
  <div class="space-y-3 t-texto" data-buscar-sinapi>
    {#if r && !r.mes}
      <p class="t-legenda text-alerta">Nenhum mês do SINAPI importado. Importe em Catálogo → Importar o SINAPI.</p>
    {/if}
    <form class="flex flex-wrap items-end gap-2" onsubmit={(e) => { e.preventDefault(); buscar(); }}>
      <label class="min-w-[220px] flex-1"><span class="rotulo">Código ou descrição</span><input class="input" bind:value={texto} placeholder="ex.: servente, 88316" /></label>
      <label><span class="rotulo">UF</span><select class="input w-24" bind:value={uf}>{#each UFS as u (u)}<option value={u}>{u}</option>{/each}</select></label>
      <label><span class="rotulo">Tipo</span><select class="input" bind:value={tipo}><option value="">Os dois</option><option value="insumo">Insumo</option><option value="composicao">Composição</option></select></label>
      <label class="flex items-center gap-1.5 pb-2 t-legenda"><input type="checkbox" bind:checked={desonerado} /> Desonerado</label>
      <button class="btn btn-primario" type="submit" disabled={buscando}>Buscar</button>
    </form>
    {#if r?.mes}<p class="t-legenda text-texto-3">Preços de {mesBr(r.mes)} em {uf}, {desonerado ? 'com' : 'sem'} desoneração.</p>{/if}
    {#if r?.itens.length}
      <div class="max-h-[50vh] overflow-y-auto">
        <table class="tabela">
          <thead><tr><th>Código</th><th>Descrição</th><th>Un.</th><th class="num">Preço</th><th></th></tr></thead>
          <tbody>
            {#each r.itens as p (p.tipo + p.codigo)}
              <tr data-sinapi={p.codigo}>
                <td class="t-legenda whitespace-nowrap">{p.codigo}<div class="text-texto-3">{p.tipo === 'insumo' ? 'insumo' : 'composição'}</div></td>
                <td class="t-legenda">{p.descricao}</td>
                <td class="t-legenda">{p.unidade ?? ''}</td>
                <td class="num t-legenda whitespace-nowrap">{p.preco ? moeda(p.preco) : '—'}</td>
                <td><button class="btn btn-sm" onclick={() => usar(p)}>Usar</button></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {:else if r?.mes && texto}
      <p class="t-legenda text-texto-3">Nada achado. Tente menos palavras ou o código.</p>
    {/if}
  </div>
</Modal>
