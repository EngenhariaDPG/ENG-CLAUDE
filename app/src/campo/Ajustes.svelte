<script lang="ts">
  // Os ajustes do Eng Campo (fase 15, F15-R01): o pareamento com o Eng ERP, os dados da empresa que vão no relatório
  // e a versão do aplicativo. Fase 32: "Computador novo" (F32-R01: mandar tudo de novo para o ERP pareado agora) e a
  // cópia de segurança (F32-R02: tudo num arquivo, aberto no compartilhar do Android).
  import { onMount } from 'svelte';
  import { dataHora } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import { abrirArquivo, noAparelho, textoDoErro } from './nativo';
  import { campo, copiaDeSeguranca } from './nucleo.svelte';
  import { ir } from './navegacao.svelte';
  import { paraBase64, resumoDaCopia } from './recuperacao';
  import { reenviarAgora } from './sincronia';

  let versao = $state('');
  onMount(async () => {
    if (!noAparelho) return void (versao = 'no navegador');
    try {
      const { getVersion } = await import('@tauri-apps/api/app');
      versao = await getVersion();
    } catch {
      versao = '';
    }
  });
  const d = $derived(campo.dados);

  // F32-R01: o envio de tudo pede a confirmação na própria tela (o segundo botão)
  let confirmando = $state(false);
  let ocupado = $state(false);
  /** Manda tudo de novo para o ERP pareado agora. */
  async function reenviar() {
    ocupado = true;
    try {
      await reenviarAgora();
      confirmando = false;
    } finally {
      ocupado = false;
    }
  }
  /** F32-R02: gera a cópia de segurança e abre o compartilhar (Drive, e-mail, WhatsApp). */
  async function copiar() {
    ocupado = true;
    try {
      const { nome, copia } = await copiaDeSeguranca(versao || '?');
      await abrirArquivo(nome, 'application/json', paraBase64(JSON.stringify(copia)));
      toast.ok(`Cópia de segurança: ${resumoDaCopia(copia)}`);
    } catch (e) {
      toast.erro(textoDoErro(e));
    } finally {
      ocupado = false;
    }
  }
  /** Quantas mudanças o celular guarda (as já enviadas também: o "Enviar tudo" manda de novo). */
  const guardadas = $derived(campo.mudancas.length);
</script>

<section class="space-y-3" data-ajustes>
  <h1 class="t-pagina font-semibold">Ajustes</h1>
  <div class="t-cartao space-y-2" data-ajustes-pareamento>
    <h2 class="font-semibold">Eng ERP</h2>
    {#if campo.pareamento}
      <p class="t-texto">Pareado com <span class="font-mono t-legenda">{campo.pareamento.url}</span></p>
      {#if d?.gerado_em}<p class="t-legenda text-texto-3">Dados do ERP de {dataHora(d.gerado_em)}</p>{/if}
    {:else if d}
      <p class="t-texto">Sem o computador: tudo fica no celular até parear.</p>
    {:else}
      <p class="t-texto">Ainda não pareado.</p>
    {/if}
    <button class="btn min-h-11 w-full justify-center" onclick={() => ir({ nome: 'parear' })} data-abrir-parear>
      {campo.pareamento ? 'Parear de novo' : 'Parear com o Eng ERP'}</button>
  </div>
  {#if d}
    <dl class="t-cartao grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 t-texto">
      <dt class="text-texto-3">Empresa</dt><dd>{d.empresa || '—'}</dd>
      <dt class="text-texto-3">Responsável técnico</dt><dd>{d.rt_nome ?? '—'}</dd>
      <dt class="text-texto-3">CREA</dt><dd>{d.rt_crea ?? '—'}</dd>
    </dl>
    <p class="t-legenda text-texto-3">A empresa e o RT saem no relatório em PDF. Depois de parear, vêm do Eng ERP.</p>
  {/if}
  <div class="t-cartao space-y-2" data-computador-novo>
    <h2 class="font-semibold">Computador novo</h2>
    <p class="t-texto">Formatou ou trocou o computador? Pareie com o Eng ERP novo e mande de novo tudo o que está no celular
      ({guardadas} cadastro(s) e mudança(s), {campo.fila.length} inspeção(ões)). No ERP, aceite em Equipamentos → Vindos do celular.</p>
    {#if !confirmando}
      <button class="btn min-h-11 w-full justify-center" disabled={ocupado || !campo.pareamento || campo.sincronizando} onclick={() => (confirmando = true)} data-reenviar>
        Enviar tudo para um computador novo</button>
      {#if !campo.pareamento}<p class="t-legenda text-texto-3">Pareie com o Eng ERP do computador novo antes.</p>{/if}
    {:else}
      <p class="t-legenda" data-reenviar-aviso>Vai para <span class="font-mono">{campo.pareamento?.url}</span>. Se este ERP já recebeu, ele não repete o que já tem.</p>
      <div class="flex gap-2">
        <button class="btn min-h-11 flex-1 justify-center" onclick={() => (confirmando = false)}>Cancelar</button>
        <button class="btn btn-primario min-h-11 flex-1 justify-center" disabled={ocupado} onclick={reenviar} data-reenviar-sim>
          {ocupado ? 'Enviando…' : 'Sim, enviar tudo'}</button>
      </div>
    {/if}
  </div>
  <div class="t-cartao space-y-2" data-copia>
    <h2 class="font-semibold">Cópia de segurança</h2>
    <p class="t-texto">Grava num arquivo tudo o que o celular guarda (cadastros, inspeções, fotos e arquivos). Guarde no Drive ou mande para você mesmo.</p>
    <button class="btn min-h-11 w-full justify-center" disabled={ocupado} onclick={copiar} data-copia-gerar>Gerar a cópia de segurança</button>
  </div>
  {#if versao}<p class="t-legenda text-texto-3" data-versao>Eng Campo {versao}</p>{/if}
</section>
