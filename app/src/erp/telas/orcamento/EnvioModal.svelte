<script lang="ts">
  // Depois de marcar como enviado: a mensagem pronta (dá para mudar) e os botões para abrir o WhatsApp
  // ou o e-mail com ela. O Eng não manda nada sozinho: o PDF você anexa (Proposta → Salvar como PDF).
  import { abrirLink, copiar } from '../../api';
  import type { Envio } from '../../gerado/api';
  import { codificarUrl, numeroWhatsapp } from '$lib/formato';
  import Modal from '$lib/ui/Modal.svelte';

  let { aberto = $bindable(false), envio, onproposta }: { aberto?: boolean; envio: Envio | null; onproposta: () => void } = $props();
  let texto = $state('');
  $effect(() => {
    if (envio) texto = envio.mensagem;
  });
  const zap = $derived(numeroWhatsapp(envio?.telefone));
  const assunto = $derived(envio ? `Proposta ${envio.orcamento.codigo} — ${envio.orcamento.dados.titulo}` : '');
</script>

<Modal bind:aberto titulo="Mandar a proposta" largura="max-w-xl">
  <p class="mb-2 text-[12px] text-texto-2">O orçamento ficou como <b>enviado</b>. Salve a proposta em PDF e mande com a mensagem:</p>
  <textarea class="input font-sans" rows="8" bind:value={texto}></textarea>
  {#snippet rodape()}
    <button class="btn mr-auto" onclick={onproposta}>Proposta em PDF</button>
    <button class="btn" onclick={() => copiar(texto, 'Mensagem copiada')}>Copiar</button>
    {#if envio?.email}<button class="btn" onclick={() => abrirLink(`mailto:${envio?.email}?subject=${codificarUrl(assunto)}&body=${codificarUrl(texto)}`)}>E-mail</button>{/if}
    {#if zap}<button class="btn btn-primario" onclick={() => abrirLink(`https://wa.me/${zap}?text=${codificarUrl(texto)}`)}>WhatsApp</button>{/if}
  {/snippet}
</Modal>
