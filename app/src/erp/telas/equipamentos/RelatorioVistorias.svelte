<script lang="ts">
  // O relatório de vistorias do período (fase 31, F31-R02): o Denys escolhe só o resumo ou o resumo com o relatório
  // completo de cada vistoria; o PDF sai com o período, os filtros e o agrupamento da aba Vistorias e aparece aqui,
  // com o "Baixar" (como o relatório da obra, fase 18).
  import { chamar, tratarErro } from '../../api';
  import type { FiltroVistorias } from '../../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import Modal from '$lib/ui/Modal.svelte';

  let { aberto = $bindable(false), filtro, total }: { aberto?: boolean; filtro: FiltroVistorias; total: number } = $props();

  // o máximo do servidor com os completos (`MAXIMO_COM_COMPLETOS`)
  const MAXIMO = 120;
  let completos = $state(false);
  let gerando = $state(false);
  let pdf = $state<{ url: string; nome: string } | null>(null);

  // a janela fechada esquece o PDF (o próximo sai com o filtro novo)
  $effect(() => {
    if (aberto) return;
    if (pdf) URL.revokeObjectURL(pdf.url);
    pdf = null;
  });

  /** Gera o PDF e mostra aqui. */
  async function gerar() {
    gerando = true;
    try {
      const r = await chamar('equipamento_vistorias_relatorio', { filtro, completos });
      if (pdf) URL.revokeObjectURL(pdf.url);
      pdf = { url: URL.createObjectURL(await (await fetch(r.pdf)).blob()), nome: r.nome };
    } catch (e) {
      tratarErro(e);
    } finally {
      gerando = false;
    }
  }
</script>

<Modal bind:aberto titulo="Relatório do período" largura={pdf ? 'max-w-4xl' : 'max-w-xl'}>
  <div class="space-y-3" data-relatorio-vistorias>
    <p class="t-texto">{total} vistoria{total === 1 ? '' : 's'} de {dataBr(filtro.de)} a {dataBr(filtro.ate)}, com os filtros e o agrupamento da tela.</p>
    <fieldset class="space-y-2">
      <label class="flex items-start gap-2"><input type="radio" name="tipo-relatorio" checked={!completos} onchange={() => (completos = false)} data-so-resumo />
        <span><span class="font-medium">Só o resumo</span><br /><span class="t-legenda text-texto-2">Os totais e uma tabela por grupo, com os itens e as pendências de cada vistoria.</span></span></label>
      <label class="flex items-start gap-2"><input type="radio" name="tipo-relatorio" checked={completos} onchange={() => (completos = true)} disabled={total > MAXIMO} data-com-completos />
        <span><span class="font-medium">Resumo e o relatório completo de cada vistoria</span><br /><span class="t-legenda text-texto-2">Depois do resumo, cada vistoria inteira, com o checklist e as fotos. {total > MAXIMO ? `Até ${MAXIMO} vistorias: diminua o período.` : 'Pode levar alguns segundos.'}</span></span></label>
    </fieldset>
    {#if pdf}
      <div class="flex items-center justify-between gap-2"><span class="t-legenda text-texto-2">{pdf.nome}</span>
        <a class="btn btn-sm" href={pdf.url} download={pdf.nome} data-baixar>Baixar</a></div>
      <iframe src={pdf.url} title="Relatório de vistorias" class="h-[70vh] w-full rounded-[2px] border border-borda bg-white" data-pdf></iframe>
    {/if}
  </div>
  {#snippet rodape()}
    <button class="btn btn-primario" disabled={gerando || !total} onclick={gerar} data-gerar>{gerando ? 'Gerando…' : pdf ? 'Gerar de novo' : 'Gerar o PDF'}</button>
  {/snippet}
</Modal>
