<script lang="ts">
  // O Eng Campo (fase 8, etapa E3; 1.1: etapa G): a casca de celular, sem o menu do ERP. As telas:
  //   Parear       — ler o código QR do ERP (Configurações → Eng Campo) ou colar o texto dele;
  //   Equipamentos — a cópia do ERP com as mudanças do celular por cima, sem rede; "Novo equipamento" e
  //                  "Nova obra" criam na rua (F8-R11);
  //   Ficha        — a obra, os arquivos (F8-R14), a inspeção e as mudanças: outra obra, saída, correções (F8-R12);
  //   Inspeção     — a mesma tela do ERP (`FazerInspecao`), com tudo guardado no aparelho;
  //   Relatório    — o PDF da inspeção feito no celular e o compartilhar (e-mail, WhatsApp…);
  //   Para enviar  — as inspeções e as mudanças; no Wi-Fi do escritório, manda tudo e baixa os dados de novo.
  // Fase 13 (F13-R01 e F13-R03): no primeiro uso, "Começar sem o computador" libera tudo sem parear (com a empresa,
  // o RT e o CREA para o PDF). Ao parear, o celular manda sozinho o que foi feito antes.
  import { onMount } from 'svelte';
  import { data as dataBr, dataHora } from '$lib/formato';
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import { toast } from '$lib/toast.svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import FazerInspecao from '../erp/ui/inspecao/FazerInspecao.svelte';
  import { SITUACAO } from '../erp/telas/equipamentos/comum';
  import { compartilhar, gerarPdf, textoDoErro } from './nativo';
  import FichaEquipamento from './FichaEquipamento.svelte';
  import FormObra from './FormObra.svelte';
  import LeitorQr from './LeitorQr.svelte';
  import NovoEquipamento from './NovoEquipamento.svelte';
  import { aEnviar, campo, carregar, comecarSemComputador, lerQr, mudar, parear, sincronizar, servicoDoCampo, visao, type NaFila } from './nucleo.svelte';
  import { montarRelatorio } from './relatorio';
  import { descrever, idProvisorio } from './visao';
  import type { DadosObra } from '../erp/gerado/api';

  let tela = $state<'lista' | 'parear' | 'inspecao' | 'fila' | 'ficha' | 'novo-equipamento' | 'nova-obra'>('lista');
  const v = $derived(visao());
  let obraNova = $state<DadosObra>(obraVazia());
  function obraVazia(): DadosObra {
    return { nome: '', endereco: null, cidade: null, uf: null, construtora: null, contato_nome: null, contato_telefone: null, observacoes: null };
  }
  /** A obra nova sozinha (F8-R11 passo 2): o RT registra antes da visita. */
  async function salvarObra() {
    try {
      await mudar({ tipo: 'obra_nova', dados: { local_id: idProvisorio(), obra: $state.snapshot(obraNova) } });
      toast.ok('Obra guardada no celular: vai para o ERP na sincronia');
      obraNova = obraVazia();
      tela = 'lista';
    } catch (e) {
      erro(e);
    }
  }
  const emObra = $derived(v.equipamentos.filter((e) => e.obra));
  const foraDeObra = $derived(v.equipamentos.filter((e) => !e.obra));
  const paraEnviar = $derived(aEnviar());
  /** o modo sem computador: a cópia só no celular, ainda sem parear (F13-R01) */
  const semComputador = $derived(!campo.pareamento && !!campo.dados);
  let inicio = $state({ empresa: '', rt_nome: '', rt_crea: '' });
  async function comecar() {
    try {
      await comecarSemComputador($state.snapshot(inicio));
      toast.ok('Pronto: tudo fica no celular até parear com o Eng ERP');
      tela = 'lista';
    } catch (e) {
      erro(e);
    }
  }
  let equipamentoAberto = $state<number | null>(null);
  let textoQr = $state('');
  let ocupado = $state(false);
  /** a tela da câmera do QR está aberta (`LeitorQr.svelte`) */
  let lendoQr = $state(false);
  /**
   * O pareamento na tela (1.0.3): "conectando" enquanto o celular chama o ERP (até 20 s) e o erro
   * fixo, com o que conferir. Na 1.0.2 a câmera fechava ao ler o código e, sem aviso nenhum, o
   * celular esperava o ERP; a falha vinha num aviso que some em 7 segundos.
   */
  let pareando = $state<{ tipo: 'conectando' | 'erro'; texto: string; url: string } | null>(null);

  onMount(async () => {
    await carregar();
    if (!campo.pareamento && !campo.dados) tela = 'parear';
  });

  // `textoDoErro`: os plugins do Tauri rejeitam com objetos; o `String(e)` mostrava "[object Object]"
  const erro = (e: unknown) => toast.erro(textoDoErro(e));

  /** O código lido pela câmera: fica à vista no campo do texto (e serve para o "Tentar de novo"). */
  function lido(t: string) {
    lendoQr = false;
    textoQr = t;
    confirmarPareamento(t);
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
      // F13-R03: o que foi feito antes vai para o ERP já, sem esperar o toque
      if (aEnviar()) {
        tela = 'fila';
        await sincronizarAgora();
      } else tela = 'lista';
    } catch (e) {
      pareando = { tipo: 'erro', texto: textoDoErro(e), url };
    } finally {
      ocupado = false;
    }
  }
  async function sincronizarAgora() {
    try {
      const r = await sincronizar();
      const partes = [`${r.enviadas} inspeção(ões) enviada(s)`];
      if (r.mudancas) partes.push(`${r.mudancas} mudança(s) para importar no ERP`);
      if (r.falharam) partes.push(`${r.falharam} com erro`);
      if (r.arquivosComErro) partes.push(`${r.arquivosComErro} arquivo(s) para baixar na próxima`);
      toast.ok(`${partes.join('; ')}; dados atualizados`);
      if (r.recusadas.length) toast.erro(`O ERP recusou ${r.recusadas.length} mudança(s): ${r.recusadas.map((m) => descrever(m.mudanca, v)).join('; ')}`);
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
  const nomeDe = (id: number) => v.equipamentos.find((e) => e.resumo.id === id)?.resumo.identificacao ?? `equipamento ${id}`;
  const abrirFicha = (id: number) => { equipamentoAberto = id; tela = 'ficha'; };
</script>

<div class="mx-auto min-h-screen max-w-xl bg-fundo text-texto" data-campo>
  <header class="sticky top-0 z-10 flex items-center gap-2 border-b border-borda bg-superficie px-4 py-3">
    <button class="font-semibold" onclick={() => (tela = 'lista')}>Eng Campo</button>
    <span class="flex-1"></span>
    {#if campo.dados}
      <button class="btn btn-sm" data-ir-fila onclick={() => (tela = 'fila')}>Para enviar ({paraEnviar})</button>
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
        <button class="btn btn-primario min-h-12 w-full justify-center" onclick={() => { pareando = null; lendoQr = true; }} disabled={ocupado} data-ler-qr>Ler o código QR</button>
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
        {#if !campo.dados}
          <!-- F13-R01: o primeiro uso sem o computador; os dados vão para o relatório em PDF do celular -->
          <div class="t-cartao space-y-2" data-sem-computador>
            <h2 class="font-semibold">Ainda sem o computador?</h2>
            <p class="t-legenda text-texto-2">Comece a inspecionar agora. Tudo fica no celular e vai para o Eng ERP quando você parear.</p>
            <input class="input w-full" bind:value={inicio.empresa} placeholder="Nome da empresa (opcional)" data-inicio-empresa />
            <input class="input w-full" bind:value={inicio.rt_nome} placeholder="Responsável técnico (opcional)" data-inicio-rt />
            <input class="input w-full" bind:value={inicio.rt_crea} placeholder="CREA (opcional)" data-inicio-crea />
            <button class="btn min-h-12 w-full justify-center" onclick={comecar} data-comecar-sem-computador>Começar sem o computador</button>
          </div>
        {/if}
      </section>
    {:else if tela === 'ficha' && equipamentoAberto}
      <FichaEquipamento id={equipamentoAberto} oninspecionar={() => (tela = 'inspecao')} onvoltar={() => (tela = 'lista')} />
    {:else if tela === 'novo-equipamento'}
      <NovoEquipamento onpronto={abrirFicha} oncancelar={() => (tela = 'lista')} />
    {:else if tela === 'nova-obra'}
      <section class="space-y-3" data-nova-obra>
        <h1 class="t-pagina font-semibold">Obra nova</h1>
        <FormObra bind:dados={obraNova} onsalvar={salvarObra} oncancelar={() => (tela = 'lista')} />
      </section>
    {:else if tela === 'inspecao' && equipamentoAberto}
      <button class="mb-2 t-legenda text-texto-3" onclick={() => (tela = 'ficha')}>‹ {nomeDe(equipamentoAberto)}</button>
      <FazerInspecao equipamento={equipamentoAberto} servico={servicoDoCampo}
        onconcluida={() => { toast.ok(semComputador ? 'Inspeção guardada no celular: gere o relatório; ela vai para o ERP ao parear' : 'Inspeção guardada no celular: gere o relatório ou sincronize no escritório'); tela = 'fila'; }} />
    {:else if tela === 'fila'}
      <section class="space-y-3" data-fila>
        <h1 class="t-pagina font-semibold">Para enviar ao ERP</h1>
        {#if semComputador}
          <p class="t-cartao t-texto" data-aviso-sem-computador>O envio começa quando você parear com o Eng ERP. Até lá, tudo fica guardado no celular.</p>
          <button class="btn btn-primario min-h-12 w-full justify-center" onclick={() => (tela = 'parear')} data-ir-parear>Parear com o Eng ERP</button>
        {:else}
          <button class="btn btn-primario min-h-12 w-full justify-center" disabled={campo.sincronizando} onclick={sincronizarAgora} data-sincronizar>
            {campo.sincronizando ? 'Sincronizando…' : 'Sincronizar no Wi-Fi do escritório'}</button>
        {/if}
        {#each campo.fila as f (f.nova.uuid)}
          <div class="t-cartao space-y-2" data-na-fila={f.nova.equipamento_id}>
            <p class="font-medium">{nomeDe(f.nova.equipamento_id)} · {dataBr(f.nova.data)}</p>
            <p class="t-legenda text-texto-3">{f.nova.itens.length} itens · {f.nova.itens.filter((i) => i.resposta === 'nao_conforme').length} não conformes</p>
            {#if f.erro}<p class="t-legenda text-perigo">{f.erro}</p>{/if}
            <button class="btn min-h-11 w-full justify-center" onclick={() => relatorio(f)} data-relatorio>Relatório em PDF e compartilhar</button>
          </div>
        {/each}
        {#each campo.mudancas as m (m.uuid)}
          <div class="t-cartao space-y-1" data-mudanca-na-fila={m.mudanca.tipo}>
            <p class="font-medium">{descrever(m.mudanca, v)}</p>
            <p class="t-legenda {m.enviada ? 'text-texto-3' : 'text-alerta'}">{m.enviada ? 'No ERP, esperando a importação ("Vindos do celular")' : semComputador ? 'A enviar ao parear' : 'A enviar na sincronia'}</p>
            {#if m.erro}<p class="t-legenda text-perigo">{m.erro}</p>{/if}
          </div>
        {/each}
        {#if !campo.fila.length && !campo.mudancas.length}
          <p class="t-legenda text-texto-3">Nada esperando: tudo já está no ERP.</p>
        {/if}
      </section>
    {:else}
      <section class="space-y-2" data-lista>
        <h1 class="t-pagina font-semibold">Equipamentos</h1>
        {#if campo.dados}
          {#if semComputador}
            <p class="t-legenda text-texto-3" data-modo-sem-computador>Sem o computador: tudo fica no celular até parear</p>
          {:else}
            <p class="t-legenda text-texto-3">Dados do ERP de {dataHora(campo.dados.gerado_em)}</p>
          {/if}
          <div class="grid grid-cols-2 gap-2">
            <button class="btn min-h-11 justify-center" onclick={() => (tela = 'novo-equipamento')} data-novo-equipamento-abrir>Novo equipamento</button>
            <button class="btn min-h-11 justify-center" onclick={() => (tela = 'nova-obra')} data-nova-obra-abrir>Nova obra</button>
          </div>
          {#each [['Em obra', emObra], ['Fora de obra', foraDeObra]] as const as [titulo, lista] (titulo)}
            {#if lista.length}<h2 class="pt-2 t-legenda font-semibold text-texto-2">{titulo}</h2>{/if}
            {#each lista as e (e.resumo.id)}
              {@const s = e.resumo.situacao}
              <button class="t-cartao block w-full space-y-1 text-left" data-equipamento={e.resumo.id} onclick={() => abrirFicha(e.resumo.id)}>
                <span class="flex items-center justify-between gap-2">
                  <span class="font-medium">{e.resumo.identificacao}</span>
                  {#if v.pendentes.has(e.resumo.id)}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA.amarelo}">mudança para o ERP</span>
                  {:else if s}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA[SITUACAO[s][1]]}">{SITUACAO[s][0]}</span>{/if}
                </span>
                {#if e.obra}<span class="block t-legenda text-texto-2">{e.obra.nome}{e.obra.construtora ? ` · ${e.obra.construtora}` : ''}</span>{/if}
                <span class="block t-legenda text-texto-3">{e.resumo.parceiro_nome}{e.resumo.proxima ? ` · próxima ${dataBr(e.resumo.proxima)}` : ''}{e.pendencias.length ? ` · ${e.pendencias.length} pendência(s)` : ''}</span>
              </button>
            {/each}
          {/each}
          {#if !v.equipamentos.length}<p class="t-legenda text-texto-3">Nenhum equipamento ainda. Crie um aqui ou no ERP.</p>{/if}
        {:else}
          <p class="t-legenda text-texto-3">Pareie com o ERP para trazer os equipamentos, ou comece sem o computador na tela de parear.</p>
        {/if}
      </section>
    {/if}
  </main>
</div>
{#if lendoQr}
  <LeitorQr onlido={lido} oncancelar={() => (lendoQr = false)} onerro={(e) => { lendoQr = false; pareando = { tipo: 'erro', texto: textoDoErro(e), url: '' }; }} />
{/if}
<Toasts />
