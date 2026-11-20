<script lang="ts">
  import { abrirLink, chamar, copiar, executar, tratarErro } from '$lib/api';
  import { codificarUrl, numeroWhatsapp, telefone as fmtTel } from '$lib/formato';
  import type { Rascunho, Tarefa } from '$lib/tipos';
  import Modal from '$lib/ui/Modal.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let { aberto = $bindable(false), tarefa, onmudou }: { aberto?: boolean; tarefa: Tarefa | null; onmudou?: () => void } = $props();

  let r = $state<Rascunho | null>(null);
  let assunto = $state('');
  let texto = $state('');
  let para = $state('');
  let emailPronto = $state(false);
  let melhorando = $state(false);
  let perguntarConcluir = $state(false);

  $effect(() => {
    if (aberto && tarefa) carregar(false);
  });

  async function carregar(ia: boolean) {
    if (!tarefa) return;
    if (ia) melhorando = true;
    else r = null;
    try {
      const x = await chamar('tarefa_rascunho', { id: tarefa.id, ia });
      r = x;
      assunto = x.assunto;
      texto = x.texto;
      para = x.para_email ?? '';
      perguntarConcluir = false;
      if (!ia) {
        const s = await chamar('email_status').catch(() => null);
        emailPronto = !!s?.config.ativo;
      }
    } catch (e) {
      tratarErro(e);
    } finally {
      melhorando = false;
    }
  }

  async function enviarEmail() {
    if (!r || !tarefa) return;
    const ok = await executar('email_enviar', {
      dados: {
        tipo: r.tipo_envio, lead_id: r.lead_id, empresa_id: r.empresa_id, tarefa_id: tarefa.id,
        para, nome_para: r.para_nome, assunto, corpo: texto, em_resposta_a: r.em_resposta_a,
      },
    }, 'E-mail na fila: sai em instantes, e a tarefa é concluída quando sair');
    if (ok) {
      aberto = false;
      onmudou?.();
    }
  }
  function whatsapp() {
    const n = numeroWhatsapp(r?.whatsapp);
    if (!n) return;
    abrirLink(`https://wa.me/${n}?text=${codificarUrl(texto)}`);
    perguntarConcluir = true;
  }
  async function concluir() {
    if (!tarefa) return;
    if (await executar('tarefa_concluir', { id: tarefa.id, resultado: 'Mensagem enviada' }, 'Tarefa concluída')) {
      aberto = false;
      onmudou?.();
    }
  }
</script>

<Modal bind:aberto titulo="Mensagem pronta" largura="max-w-2xl">
  {#if !r}
    <Carregando />
  {:else if !r.tem_mensagem}
    <p class="text-[13px] text-texto-2">Esta tarefa não é de contato com cliente.</p>
  {:else}
    <p class="mb-3 text-[12px] text-texto-2">
      {tarefa?.titulo}
      {#if r.origem === 'ia'}<span class="ml-1 rounded-full bg-acento-suave px-1.5 text-acento">reescrita pela IA — revise</span>{/if}
    </p>
    <div class="space-y-2">
      {#if r.para_email || emailPronto}
        <Campo rotulo="Para (e-mail)"><input class="input" bind:value={para} placeholder="sem e-mail cadastrado" /></Campo>
        <Campo rotulo="Assunto"><input class="input" bind:value={assunto} /></Campo>
      {/if}
      <textarea class="input font-[inherit] leading-relaxed" rows="10" bind:value={texto}></textarea>
      <div class="flex flex-wrap items-center gap-2 text-[12px] text-texto-3">
        {#if r.para_nome}<span>Para: {r.para_nome}</span>{/if}
        {#if r.whatsapp}<span>· WhatsApp {fmtTel(r.whatsapp)}</span>{/if}
        {#if r.telefone}<span>· Tel. {fmtTel(r.telefone)}</span>{/if}
        {#if r.em_resposta_a}<span>· responde na mesma conversa</span>{/if}
      </div>
    </div>
    {#if perguntarConcluir}
      <div class="mt-3 flex items-center gap-2 rounded-[2px] border border-acento/30 bg-acento-suave px-3 py-2 text-[13px]">
        Enviou? <button class="btn btn-sm btn-primario" onclick={concluir}>Sim, concluir a tarefa</button>
        <button class="btn btn-sm btn-fantasma" onclick={() => (perguntarConcluir = false)}>Ainda não</button>
      </div>
    {/if}
  {/if}
  {#snippet rodape()}
    {#if r?.tem_mensagem}
      <button class="btn btn-fantasma mr-auto" disabled={melhorando} onclick={() => carregar(true)} title="A IA reescreve com o histórico do cliente"><Icone nome="ia" tamanho={13} />{melhorando ? 'Reescrevendo…' : 'Melhorar com a IA'}</button>
      <button class="btn" onclick={() => { copiar(r?.para_email ? `Assunto: ${assunto}\n\n${texto}` : texto); perguntarConcluir = true; }}><Icone nome="copiar" tamanho={13} />Copiar</button>
      {#if numeroWhatsapp(r.whatsapp)}<button class="btn" onclick={whatsapp}><Icone nome="whatsapp" tamanho={13} />WhatsApp</button>{/if}
      {#if emailPronto}
        <button class="btn btn-primario" disabled={!para.includes('@')} onclick={enviarEmail}><Icone nome="email" tamanho={13} />Enviar pelo Gmail</button>
      {:else if para}
        <button class="btn" onclick={() => { abrirLink(`mailto:${para}?subject=${codificarUrl(assunto)}&body=${codificarUrl(texto)}`); perguntarConcluir = true; }}><Icone nome="email" tamanho={13} />Abrir no e-mail</button>
      {/if}
    {/if}
  {/snippet}
</Modal>
