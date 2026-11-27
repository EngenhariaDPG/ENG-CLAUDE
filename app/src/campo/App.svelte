<script lang="ts">
  // O Eng Campo (fase 8, etapa E3): a casca de celular, sem o menu do ERP. As telas:
  //   Parear       — ler o código QR do ERP (Configurações → Eng Campo) ou colar o texto dele;
  //   Equipamentos — a cópia do ERP, com a obra e o prazo da próxima inspeção, sem rede;
  //   Inspeção     — a mesma tela do ERP (`FazerInspecao`), com tudo guardado no aparelho;
  //   Relatório    — o PDF da inspeção feito no celular e o compartilhar (e-mail, WhatsApp…);
  //   Sincronizar  — no Wi-Fi do escritório, manda a fila e baixa os dados de novo.
  import { onMount } from 'svelte';
  import { data as dataBr, dataHora } from '$lib/formato';
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import { toast } from '$lib/toast.svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import FazerInspecao from '../erp/ui/inspecao/FazerInspecao.svelte';
  import { SITUACAO } from '../erp/telas/equipamentos/comum';
  import { cancelarLeitura, compartilhar, gerarPdf, lerQrPelaCamera, noAparelho, textoDoErro } from './nativo';
  import { campo, carregar, lerQr, parear, sincronizar, servicoDoCampo, type NaFila } from './nucleo.svelte';
  import { montarRelatorio } from './relatorio';

  let tela = $state<'lista' | 'parear' | 'inspecao' | 'fila'>('lista');
  let equipamentoAberto = $state<number | null>(null);
  let textoQr = $state('');
  let ocupado = $state(false);
  /** a câmera está aberta (a página fica transparente e mostra só a moldura e o Cancelar) */
  let lendoQr = $state(false);
  /**
   * O pareamento na tela (1.0.3): "conectando" enquanto o celular chama o ERP (até 20 s) e o erro
   * fixo, com o que conferir. Na 1.0.2 a câmera fechava ao ler o código e, sem aviso nenhum, o
   * celular esperava o ERP; a falha vinha num aviso que some em 7 segundos.
   */
  let pareando = $state<{ tipo: 'conectando' | 'erro'; texto: string; url: string } | null>(null);

  onMount(async () => {
    await carregar();
    if (!campo.pareamento) tela = 'parear';
  });

  // `textoDoErro`: os plugins do Tauri rejeitam com objetos; o `String(e)` mostrava "[object Object]"
  const erro = (e: unknown) => toast.erro(textoDoErro(e));

  async function lerCamera() {
    if (!noAparelho) return toast.erro('Sem câmera aqui: cole o texto do código');
    lendoQr = true;
    try {
      const t = await lerQrPelaCamera();
      lendoQr = false;
      if (t === null) return; // cancelada: volta à tela sem aviso
      textoQr = t; // o texto lido fica à vista (e serve para o "Tentar de novo")
      if (!t.trim()) throw new Error('A câmera fechou sem ler o código: tente de novo, com o código QR inteiro na moldura');
      await confirmarPareamento(t);
    } catch (e) {
      erro(e);
    } finally {
      lendoQr = false;
    }
  }
  async function confirmarPareamento(t: string) {
    let url = '';
    try {
      url = lerQr(t).url;
    } catch (e) {
      pareando = { tipo: 'erro', texto: textoDoErro(e), url: '' };
      return;
    }
    ocupado = true;
    pareando = { tipo: 'conectando', texto: `Código lido. Conectando ao Eng ERP em ${url}…`, url };
    try {
      await parear(t);
      pareando = null;
      toast.ok(`Pareado: ${campo.dados?.equipamentos.length ?? 0} equipamento(s) no celular`);
      tela = 'lista';
    } catch (e) {
      pareando = { tipo: 'erro', texto: textoDoErro(e), url };
    } finally {
      ocupado = false;
    }
  }
  async function sincronizarAgora() {
    try {
      const r = await sincronizar();
      toast.ok(`${r.enviadas} inspeção(ões) enviada(s)${r.falharam ? `; ${r.falharam} com erro` : ''}; dados atualizados`);
    } catch (e) {
      erro(e);
    }
  }
  /** O PDF da inspeção da fila e o compartilhar do Android (F8-R06). */
  async function relatorio(f: NaFila) {
    try {
      const nome = `inspecao-${f.nova.data}-${f.nova.equipamento_id}.pdf`;
      const caminho = await gerarPdf(nome, await montarRelatorio(f));
      await compartilhar(caminho);
    } catch (e) {
      erro(e);
    }
  }
  const nomeDe = (id: number) => campo.dados?.equipamentos.find((e) => e.resumo.id === id)?.resumo.identificacao ?? `equipamento ${id}`;
</script>

<div class="mx-auto min-h-screen max-w-xl bg-fundo text-texto" data-campo>
  <header class="sticky top-0 z-10 flex items-center gap-2 border-b border-borda bg-superficie px-4 py-3">
    <button class="font-semibold" onclick={() => (tela = 'lista')}>Eng Campo</button>
    <span class="flex-1"></span>
    {#if campo.pareamento}
      <button class="btn btn-sm" data-ir-fila onclick={() => (tela = 'fila')}>Para enviar ({campo.fila.length})</button>
    {/if}
    <button class="btn btn-sm" onclick={() => (tela = 'parear')}>Parear</button>
  </header>

  <main class="p-4">
    {#if !campo.pronto}
      <p class="t-legenda text-texto-3">Abrindo…</p>
    {:else if tela === 'parear'}
      <section class="space-y-3" data-parear>
        <h1 class="t-pagina font-semibold">Parear com o Eng ERP</h1>
        <p class="t-texto text-texto-2">No computador, abra o Eng ERP em Configurações → Eng Campo, ligue o servidor de campo e leia o código QR.</p>
        <button class="btn btn-primario min-h-12 w-full justify-center" onclick={lerCamera} disabled={ocupado}>Ler o código QR</button>
        <textarea class="input w-full font-mono t-legenda" rows="3" placeholder="Ou cole aqui o texto do código" bind:value={textoQr} data-texto-qr></textarea>
        <button class="btn min-h-11 w-full justify-center" disabled={!textoQr.trim() || ocupado} onclick={() => confirmarPareamento(textoQr)} data-parear-texto>Parear com o texto</button>
        {#if pareando?.tipo === 'conectando'}
          <p class="t-cartao t-texto" role="status" data-pareando>{pareando.texto} <span class="text-texto-3">(até 20 segundos)</span></p>
        {:else if pareando?.tipo === 'erro'}
          <!-- o erro fica na tela (não some), com o que conferir: quase sempre é a rede ou o firewall do Windows -->
          <div class="t-cartao space-y-2 border-perigo" role="alert" data-erro-pareamento>
            <p class="t-texto font-medium text-perigo">{pareando.texto}</p>
            {#if pareando.url}
              <ul class="list-disc space-y-1 pl-5 t-legenda text-texto-2">
                <li>O celular no mesmo Wi-Fi do computador (não nos dados móveis).</li>
                <li>No computador: o Eng ERP aberto, em Configurações → Eng Campo, com o servidor de campo ligado.</li>
                <li>Firewall do Windows: permita o Eng ERP. Se a rede do escritório estiver como "Pública", mude para "Privada".</li>
                <li>Teste: abra <span class="font-mono">{pareando.url}/campo/dados</span> no navegador do celular. Se aparecer "Celular não pareado…", a rede está boa.</li>
              </ul>
              <button class="btn min-h-11 w-full justify-center" disabled={ocupado} onclick={() => confirmarPareamento(textoQr)} data-tentar-de-novo>Tentar de novo</button>
            {/if}
          </div>
        {/if}
      </section>
    {:else if tela === 'inspecao' && equipamentoAberto}
      <button class="mb-2 t-legenda text-texto-3" onclick={() => (tela = 'lista')}>‹ Equipamentos</button>
      <FazerInspecao equipamento={equipamentoAberto} servico={servicoDoCampo}
        onconcluida={() => { toast.ok('Inspeção guardada no celular: gere o relatório ou sincronize no escritório'); tela = 'fila'; }} />
    {:else if tela === 'fila'}
      <section class="space-y-3" data-fila>
        <h1 class="t-pagina font-semibold">Para enviar ao ERP</h1>
        <button class="btn btn-primario min-h-12 w-full justify-center" disabled={campo.sincronizando} onclick={sincronizarAgora} data-sincronizar>
          {campo.sincronizando ? 'Sincronizando…' : 'Sincronizar no Wi-Fi do escritório'}</button>
        {#each campo.fila as f (f.nova.uuid)}
          <div class="t-cartao space-y-2" data-na-fila={f.nova.equipamento_id}>
            <p class="font-medium">{nomeDe(f.nova.equipamento_id)} · {dataBr(f.nova.data)}</p>
            <p class="t-legenda text-texto-3">{f.nova.itens.length} itens · {f.nova.itens.filter((i) => i.resposta === 'nao_conforme').length} não conformes</p>
            {#if f.erro}<p class="t-legenda text-perigo">{f.erro}</p>{/if}
            <button class="btn min-h-11 w-full justify-center" onclick={() => relatorio(f)} data-relatorio>Relatório em PDF e compartilhar</button>
          </div>
        {:else}
          <p class="t-legenda text-texto-3">Nada esperando: todas as inspeções já estão no ERP.</p>
        {/each}
      </section>
    {:else}
      <section class="space-y-2" data-lista>
        <h1 class="t-pagina font-semibold">Equipamentos</h1>
        {#if campo.dados}
          <p class="t-legenda text-texto-3">Dados do ERP de {dataHora(campo.dados.gerado_em)}</p>
          {#each campo.dados.equipamentos as e (e.resumo.id)}
            {@const s = e.resumo.situacao}
            <button class="t-cartao block w-full space-y-1 text-left" data-equipamento={e.resumo.id}
              onclick={() => { equipamentoAberto = e.resumo.id; tela = 'inspecao'; }}>
              <span class="flex items-center justify-between gap-2">
                <span class="font-medium">{e.resumo.identificacao}</span>
                {#if s}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA[SITUACAO[s][1]]}">{SITUACAO[s][0]}</span>{/if}
              </span>
              <span class="block t-legenda text-texto-2">{e.obra.nome}{e.obra.construtora ? ` · ${e.obra.construtora}` : ''}</span>
              <span class="block t-legenda text-texto-3">{e.resumo.parceiro_nome}{e.resumo.proxima ? ` · próxima ${dataBr(e.resumo.proxima)}` : ''}{e.pendencias.length ? ` · ${e.pendencias.length} pendência(s)` : ''}</span>
            </button>
          {:else}
            <p class="t-legenda text-texto-3">Nenhum equipamento em obra no ERP.</p>
          {/each}
        {:else}
          <p class="t-legenda text-texto-3">Pareie com o ERP para trazer os equipamentos.</p>
        {/if}
      </section>
    {/if}
  </main>
</div>
{#if lendoQr}
  <!-- a leitura do QR: a câmera aparece atrás da página transparente (`html.lendo-qr`, campo.html) -->
  <div class="leitura-qr fixed inset-0 z-50 flex flex-col items-center justify-between p-6" data-leitura-qr>
    <p class="rounded bg-black/70 px-3 py-2 text-center text-white">Aponte para o código QR do Eng ERP</p>
    <div class="aspect-square w-3/4 max-w-xs rounded-lg border-4 border-white/90 shadow-[0_0_0_2px_rgba(0,0,0,0.5)]"></div>
    <button class="btn min-h-12 w-full max-w-xs justify-center bg-black/70 text-white" onclick={cancelarLeitura}>Cancelar</button>
  </div>
{/if}
<Toasts />
