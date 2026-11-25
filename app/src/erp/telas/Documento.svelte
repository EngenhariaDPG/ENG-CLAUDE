<script lang="ts">
  // Um documento: a ficha (editar e gravar), de quem é (com o link), a validade e as revisões do
  // arquivo — a mais nova vale; as antigas ficam. Cada revisão: Ver (PDF e foto dentro do ERP),
  // Abrir no programa do computador (DWG, planilha), Mostrar na pasta; no navegador, Baixar.
  // "Nova revisão" anexa o arquivo corrigido; "Arquivar" tira das listas e dos avisos.
  import { chamar, executar, noDesktop, tratarErro } from '../api';
  import type { DadosDocumento, DocumentoCompleto, RevisaoDocumento } from '../gerado/api';
  import { paraErro } from '$lib/canal';
  import { data as dataBr, dataHora, tamanho } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import VerArquivo from '../ui/VerArquivo.svelte';
  import Ficha from './documentos/Ficha.svelte';
  import { abrir, ALVOS, baixar, daParaVer, prepararArquivo, ROTA_ALVO, SITUACAO } from './documentos/comum';

  let { id }: { id?: number } = $props();
  let d = $state<DocumentoCompleto | null>(null);
  let dados = $state<DadosDocumento | null>(null);
  let erros = $state<Record<string, string>>({});
  let vendo = $state<RevisaoDocumento | null>(null);
  let campo = $state<HTMLInputElement | undefined>();
  let observacao = $state('');
  let arquivar = $state(false);
  let ocupado = $state(false);

  function mostrar(r: DocumentoCompleto) {
    d = r;
    dados = structuredClone($state.snapshot(r.resumo.dados));
  }
  $effect(() => {
    if (id) chamar('documento_ver', { id }).then(mostrar, tratarErro);
  });
  const mudou = $derived(!!d && !!dados && JSON.stringify(dados) !== JSON.stringify(d.resumo.dados));

  async function gravar() {
    if (!d || !dados) return;
    erros = {};
    try {
      mostrar(await chamar('documento_salvar', { id: d.resumo.id, dados }));
      toast.ok('Ficha gravada');
    } catch (e) {
      const err = paraErro(e);
      if (err.campo) erros = { [err.campo]: err.message };
      toast.erro(err.message);
    }
  }
  /** Revisão nova: escolhe o arquivo e anexa (a anterior fica). */
  async function novaRevisao() {
    if (!d) return;
    const a = await prepararArquivo(campo?.files?.[0] ?? null);
    if (!a) return;
    ocupado = true;
    const r = await executar('documento_anexar', { id: d.resumo.id, arquivo: { caminho: a.caminho, nome: a.nome, conteudo: a.conteudo, observacao: observacao || null } }, 'Revisão anexada');
    ocupado = false;
    if (campo) campo.value = '';
    if (r) {
      observacao = '';
      mostrar(r);
    }
  }
  async function trocarArquivado(arq: boolean) {
    if (!d) return;
    const r = await executar('documento_arquivar', { id: d.resumo.id, arquivar: arq }, arq ? 'Documento arquivado' : 'Documento de volta');
    if (r) mostrar(r);
  }
</script>

<div class="w-full space-y-4 px-6 py-5">
  {#if !d || !dados}
    <Carregando />
  {:else}
    {@const r = d.resumo}
    <div class="flex flex-wrap items-center gap-2">
      <a class="t-legenda text-texto-3 hover:underline" href="#/documentos">Documentos</a>
      <span class="text-texto-3">/</span>
      <h1 class="t-pagina font-semibold">{r.dados.titulo}</h1>
      <span class="font-mono t-legenda text-texto-3">{r.codigo}</span>
      <Badge texto={SITUACAO[r.situacao][0]} tom={SITUACAO[r.situacao][1]} />
      {#if r.arquivado}<Badge texto="arquivado" tom="cinza" />{/if}
      <div class="ml-auto flex gap-2">
        {#if r.arquivado}
          <button class="btn" onclick={() => trocarArquivado(false)}>Desarquivar</button>
        {:else}
          <button class="btn btn-fantasma" onclick={() => (arquivar = true)}>Arquivar</button>
        {/if}
      </div>
    </div>

    <div class="grid gap-4 lg:grid-cols-[minmax(0,1fr)_minmax(0,1.2fr)]">
      <section class="card">
        <div class="card-titulo">Ficha</div>
        <div class="p-4">
          <p class="mb-3 t-texto">
            De quem: {#if r.dados.alvo === 'empresa'}{ALVOS.empresa}{:else}<a class="text-acento hover:underline" href="#{ROTA_ALVO[r.dados.alvo]}/{r.dados.alvo_id}">{r.alvo_nome ?? ALVOS[r.dados.alvo]}</a>{/if}
            {#if r.dados.validade}· vale até {dataBr(r.dados.validade)}{/if}
          </p>
          <Ficha bind:dados alvoNome={r.alvo_nome ?? ''} {erros} />
          <div class="mt-3 flex justify-end">
            <button class="btn btn-primario" disabled={!mudou || r.arquivado} onclick={gravar}>Gravar a ficha</button>
          </div>
        </div>
      </section>

      <section class="card">
        <div class="card-titulo">Arquivo e revisões</div>
        {#if !r.arquivado}
          <div class="flex flex-wrap items-center gap-2 border-b border-borda px-4 py-3 t-texto">
            <input class="input w-64" placeholder="O que mudou (opcional)" bind:value={observacao} />
            {#if noDesktop}
              <!-- F6-R06: uma ação principal por tela; com o arquivo já anexado, a principal é "Gravar a ficha" -->
              <button class="btn {d.revisoes.length ? '' : 'btn-primario'}" disabled={ocupado} onclick={novaRevisao}>{d.revisoes.length ? 'Nova revisão…' : 'Anexar o arquivo…'}</button>
            {:else}
              <label class="btn {d.revisoes.length ? '' : 'btn-primario'}">{d.revisoes.length ? 'Nova revisão…' : 'Anexar o arquivo…'}<input bind:this={campo} type="file" class="hidden" onchange={novaRevisao} /></label>
            {/if}
            {#if ocupado}<span class="text-texto-3">Guardando…</span>{/if}
          </div>
        {/if}
        <table class="tabela">
          <tbody>
            {#each d.revisoes as v, i (v.id)}
              <tr>
                <td class="w-16 whitespace-nowrap t-legenda">rev. {v.revisao}{#if i === 0}<div><Badge texto="vale" tom="verde" /></div>{/if}</td>
                <td><div class="font-medium {i ? 'text-texto-2' : ''}">{v.nome_arquivo}</div>
                  <div class="t-legenda text-texto-3">{tamanho(v.tamanho)} · {dataHora(v.criado_em)}{v.observacao ? ` · ${v.observacao}` : ''}</div></td>
                <td class="text-right whitespace-nowrap">
                  {#if daParaVer(v.extensao)}<button class="btn btn-sm" onclick={() => (vendo = v)}>Ver</button>{/if}
                  {#if noDesktop}
                    <button class="btn btn-sm" onclick={() => abrir(v)}>Abrir</button>
                    <button class="btn btn-fantasma btn-sm" onclick={() => abrir(v, true)}>Mostrar na pasta</button>
                  {:else}
                    <button class="btn btn-sm" onclick={() => baixar(v)}>Baixar</button>
                  {/if}
                </td>
              </tr>
            {:else}
              <tr><td class="py-4 text-center t-texto text-alerta">Ainda sem arquivo: anexe o PDF, o DWG ou a foto.</td></tr>
            {/each}
          </tbody>
        </table>
        <p class="px-4 py-2 t-legenda text-texto-3">Os arquivos ficam guardados no computador (fora do banco) e entram no backup. A revisão nova não apaga a antiga.</p>
      </section>
    </div>
  {/if}
</div>

<VerArquivo bind:revisao={vendo} />
<Confirmar bind:aberto={arquivar} titulo="Arquivar o documento?" texto="Ele sai das listas e dos avisos de validade. Nada é apagado: dá para desarquivar." rotulo="Arquivar" onconfirmar={() => trocarArquivado(true)} />
