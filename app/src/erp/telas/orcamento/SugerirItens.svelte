<script lang="ts">
  // "Sugerir pelo pedido" (0.8, ADR 0044): cola o pedido do cliente e a IA sugere os serviços do
  // catálogo e as quantidades (sem a IA, os serviços com mais palavras do pedido). A pessoa marca os
  // que quer e muda a quantidade; "Adicionar" traz cada um do catálogo, como o "+ Do catálogo".
  import { chamar, tratarErro } from '../../api';
  import type { ItemOrcamento, ItemSugerido } from '../../gerado/api';
  import Modal from '$lib/ui/Modal.svelte';

  let {
    aberto = $bindable(false),
    onadicionar,
  }: {
    aberto?: boolean;
    /** Recebe os itens prontos (do catálogo, com a quantidade escolhida). */
    onadicionar: (itens: ItemOrcamento[]) => void;
  } = $props();

  let pedido = $state('');
  let carregando = $state(false);
  let s = $state<{ itens: (ItemSugerido & { marcado: boolean })[]; com_ia: boolean; aviso: string | null } | null>(null);

  async function sugerir() {
    if (!pedido.trim()) return;
    carregando = true;
    try {
      const r = await chamar('sugestao_itens', { pedido });
      s = { itens: r.valor.map((i) => ({ ...i, marcado: true })), com_ia: r.com_ia, aviso: r.aviso };
    } catch (e) {
      tratarErro(e);
    }
    carregando = false;
  }
  /** Traz cada serviço marcado do catálogo (preço e custo de hoje) com a quantidade escolhida. */
  async function adicionar() {
    const novos: ItemOrcamento[] = [];
    try {
      for (const i of s?.itens.filter((x) => x.marcado) ?? []) {
        const item = await chamar('orcamento_item_do_catalogo', { servico_id: i.servico_id });
        novos.push({ ...item, quantidade: i.quantidade });
      }
    } catch (e) {
      tratarErro(e);
      return;
    }
    onadicionar(novos);
    aberto = false;
    s = null;
    pedido = '';
  }
</script>

<Modal bind:aberto titulo="Sugerir os itens pelo pedido" largura="max-w-2xl">
  <div class="space-y-3 p-4 text-[13px]">
    <label class="flex flex-col gap-1 text-[12px] text-texto-2">O pedido do cliente (como ele escreveu)
      <textarea class="input" rows="4" bind:value={pedido} placeholder="Preciso do PMOC dos 12 aparelhos do bloco A e do laudo da caldeira"></textarea>
    </label>
    <button type="button" class="btn" disabled={carregando || !pedido.trim()} onclick={sugerir}>{carregando ? 'Pensando…' : 'Sugerir'}</button>
    {#if s}
      <div class="text-[11px] text-texto-3">{s.com_ia ? 'Sugestão da IA — confira antes de adicionar' : (s.aviso ?? 'Sugestão sem a IA')}</div>
      {#if s.itens.length}
        <table class="tabela">
          <thead><tr><th class="w-8"></th><th>Serviço do catálogo</th><th class="w-24 text-right">Qtd.</th><th>Por quê</th></tr></thead>
          <tbody>
            {#each s.itens as i (i.servico_id)}
              <tr>
                <td><input type="checkbox" bind:checked={i.marcado} aria-label="Adicionar {i.nome}" /></td>
                <td>{i.nome}</td>
                <td><input class="input num text-right" inputmode="decimal" bind:value={i.quantidade} aria-label="Quantidade" /></td>
                <td class="text-[12px] text-texto-2">{i.motivo ?? ''}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        <button type="button" class="btn btn-primario" disabled={!s.itens.some((x) => x.marcado)} onclick={adicionar}>Adicionar os marcados</button>
      {/if}
    {/if}
  </div>
</Modal>
