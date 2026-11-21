<!-- Tela 5 — Memorial: a prévia do memorial de cálculo (HTML do `hvac-report`), impressão em PDF
     pela janela de impressão do Windows e exportação do HTML e do CSV. -->
<script lang="ts">
  import { chamar, salvarComo } from '../api';
  import { estado } from '../estado.svelte';
  import { tratarErro } from '$lib/canal';
  import { toast } from '$lib/toast.svelte';

  let html = $state('');
  let quadro: HTMLIFrameElement | undefined = $state();

  // refaz a prévia sempre que o resultado muda
  $effect(() => {
    void estado.painel?.resultado;
    chamar('hvac_memorial').then((h) => (html = h)).catch(tratarErro);
  });

  const nome = $derived(estado.painel?.projeto.obra.obra || 'memorial');
  const erros = $derived(estado.painel?.resultado.alertas.filter((a) => a.gravidade === 'erro').length ?? 0);

  async function exportar(tipo: 'html' | 'csv') {
    const caminho = await salvarComo(tipo === 'html' ? 'Salvar memorial' : 'Salvar tabela', `${nome}.${tipo}`, { nome: tipo === 'html' ? 'Página HTML' : 'Planilha CSV', extensoes: [tipo] });
    if (!caminho) return;
    try {
      await chamar(tipo === 'html' ? 'hvac_exportar_memorial' : 'hvac_exportar_csv', { caminho });
      toast.ok('Arquivo salvo');
    } catch (e) {
      tratarErro(e);
    }
  }
</script>

<div class="flex h-full flex-col">
  <div class="flex h-10 shrink-0 items-center gap-2 border-b border-borda bg-superficie px-3">
    <span class="t-cartao font-semibold">Memorial de cálculo</span>
    {#if erros}<span class="t-legenda text-perigo">{erros} erro(s) em aberto: o memorial sai com a lista de alertas no fim</span>{/if}
    <div class="ml-auto flex gap-2">
      <button class="btn btn-sm btn-primario" onclick={() => quadro?.contentWindow?.print()}>Imprimir / salvar PDF</button>
      <button class="btn btn-sm" onclick={() => exportar('html')}>Salvar HTML</button>
      <button class="btn btn-sm" onclick={() => exportar('csv')}>Tabela CSV</button>
    </div>
  </div>
  <iframe bind:this={quadro} title="Memorial" class="min-h-0 flex-1 bg-white" srcdoc={html}></iframe>
</div>
