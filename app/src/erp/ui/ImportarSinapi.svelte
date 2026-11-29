<script lang="ts">
  // "Importar o SINAPI" (fase 10, F10-R07): o Denys baixa o pacote do mês no site da Caixa (o site recusa programas) e
  // escolhe aqui o zip ou a planilha. O ERP lê os insumos e as composições, com e sem desoneração, de todas as UFs.
  import { onMount } from 'svelte';
  import { abrirLink, chamar, noDesktop, tratarErro } from '../api';
  import type { EstadoSinapi } from '../gerado/api';
  import { dataHora, inteiro } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import { prepararArquivo } from '../telas/documentos/comum';

  let { aberto = $bindable(false) }: { aberto?: boolean } = $props();
  const PAGINA_CAIXA = 'https://www.caixa.gov.br/poder-publico/modernizacao-gestao/sinapi/Paginas/default.aspx';

  let estado = $state<EstadoSinapi | null>(null);
  let lendo = $state(false);
  let campo: HTMLInputElement | undefined = $state();
  onMount(() => chamar('sinapi_estado', {}).then((e) => (estado = e)).catch(() => {}));

  async function importar(doCampo?: File | null) {
    const arquivo = await prepararArquivo(doCampo);
    if (!arquivo) return;
    lendo = true;
    try {
      estado = await chamar('sinapi_importar', { arquivo: { caminho: arquivo.caminho ?? null, nome: arquivo.nome ?? null, conteudo: arquivo.conteudo ?? null } });
      toast.ok(`SINAPI de ${estado.mes?.slice(5, 7)}/${estado.mes?.slice(0, 4)} importado: ${inteiro(estado.itens)} itens`);
    } catch (e) {
      tratarErro(e);
    } finally {
      lendo = false;
    }
  }
</script>

<Modal bind:aberto titulo="Importar o SINAPI">
  <div class="space-y-3 t-texto" data-importar-sinapi>
    <p>Os preços de referência da Caixa para a composição do serviço e do orçamento ("Buscar no SINAPI").</p>
    <ol class="list-decimal space-y-1 pl-5 t-legenda text-texto-2">
      <li>Abra a <button class="link" onclick={() => abrirLink(PAGINA_CAIXA)}>página do SINAPI na Caixa</button> e baixe o pacote do mês (o arquivo em Excel).</li>
      <li>Escolha aqui o zip baixado ou a planilha "SINAPI_Referência" de dentro dele.</li>
    </ol>
    <p class="t-legenda">
      {#if estado?.mes}Importado: <b>{estado.mes.slice(5, 7)}/{estado.mes.slice(0, 4)}</b>, {inteiro(estado.itens)} itens{estado.importado_em ? `, em ${dataHora(estado.importado_em)}` : ''}.
      {:else}Nenhum mês importado ainda.{/if}
    </p>
    <input class="hidden" type="file" accept=".zip,.xlsx" bind:this={campo} onchange={(e) => importar(e.currentTarget.files?.[0])} />
    <button class="btn btn-primario" disabled={lendo} onclick={() => (noDesktop ? importar() : campo?.click())}>
      {lendo ? 'Lendo a planilha…' : 'Escolher o arquivo'}
    </button>
  </div>
</Modal>
