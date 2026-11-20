<script lang="ts">
  // Um projeto (1.2): tudo do trabalho de um cliente num lugar só. Em cima, o código, o título, o
  // cliente, a situação e os botões de mudar a situação. Abas: Resumo (os números, a ficha, as
  // próximas etapas), Cronograma (tabela + Gantt), Orçamentos/contratos/OS, Documentos e Financeiro.
  import { chamar, executar, tratarErro } from '../api';
  import type { DadosProjeto, ProjetoCompleto, StatusProjeto } from '../gerado/api';
  import { paraErro } from '$lib/canal';
  import { data as dataBr, hojeISO } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import DocumentosDe from '../ui/DocumentosDe.svelte';
  import Cronograma from './projetos/Cronograma.svelte';
  import Ficha from './projetos/Ficha.svelte';
  import Financeiro from './projetos/Financeiro.svelte';
  import Itens from './projetos/Itens.svelte';
  import { rotuloAcao, STATUS } from './projetos/comum';
  import { alternarFixado, esquecerProjeto, fixado, lembrarProjeto } from '../recentes';
  import CabecalhoFicha from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import BarraEtapas from '$lib/ui/ficha/BarraEtapas.svelte';
  import ResumoProjeto from './projetos/ResumoProjeto.svelte';
  import { barraProjeto } from '../etapas';
  import { caminhoDoItem } from '../ficha';

  let { id }: { id?: number } = $props();
  let p = $state<ProjetoCompleto | null>(null);
  let dados = $state<DadosProjeto | null>(null);
  let erros = $state<Record<string, string>>({});
  let aba = $state('resumo');
  let mudar = $state<StatusProjeto | null>(null);
  let motivo = $state('');
  let entregue = $state(hojeISO());
  let arquivar = $state(false);

  /** Fixado (estrela): aparece em "Fixados" na tela Hoje (1.4). */
  let estrela = $state(false);
  function mostrar(r: ProjetoCompleto) {
    p = r;
    dados = structuredClone($state.snapshot(r.resumo.dados));
    // 1.4: lembra para os "Recentes" e para a tela inicial "último projeto aberto"; o arquivado sai
    const lembrado = { id: r.resumo.id, codigo: r.resumo.codigo, titulo: r.resumo.dados.titulo, cliente: r.resumo.parceiro_nome };
    if (r.resumo.arquivado) esquecerProjeto(r.resumo.id);
    else lembrarProjeto(lembrado);
    estrela = fixado(r.resumo.id);
  }
  function trocarEstrela() {
    if (!p) return;
    const r = p.resumo;
    estrela = alternarFixado({ id: r.id, codigo: r.codigo, titulo: r.dados.titulo, cliente: r.parceiro_nome });
    toast.ok(estrela ? 'Projeto fixado no Hoje' : 'Projeto solto do Hoje');
  }
  $effect(() => {
    if (id) chamar('projeto_ver', { id }).then(mostrar, tratarErro);
  });
  const mudou = $derived(!!p && !!dados && JSON.stringify(dados) !== JSON.stringify(p.resumo.dados));
  const fechado = $derived(!p || p.resumo.arquivado || p.resumo.status === 'cancelado');

  async function gravar() {
    if (!p || !dados) return;
    erros = {};
    try {
      mostrar(await chamar('projeto_salvar', { id: p.resumo.id, dados }));
      versao += 1;
      toast.ok('Ficha gravada');
    } catch (e) {
      const err = paraErro(e);
      if (err.campo) erros = { [err.campo]: err.message };
      toast.erro(err.message);
    }
  }
  async function confirmarSituacao() {
    if (!p || !mudar) return;
    const r = await executar('projeto_situacao', { id: p.resumo.id, status: mudar, motivo: motivo || null, entregue_em: mudar === 'concluido' ? entregue : null }, `Projeto ${STATUS[mudar][0]}`);
    if (r) {
      mostrar(r);
      mudar = null;
      motivo = '';
    }
  }
  async function trocarArquivado(arq: boolean) {
    if (!p) return;
    const r = await executar('projeto_arquivar', { id: p.resumo.id, arquivar: arq }, arq ? 'Projeto arquivado' : 'Projeto de volta');
    if (r) mostrar(r);
  }
  // a cada gravação o histórico do Resumo recarrega
  let versao = $state(0);
  const abas = $derived([
    { id: 'resumo', rotulo: 'Resumo' },
    { id: 'cronograma', rotulo: `Cronograma${p?.cronograma.length ? ` (${p.cronograma.length})` : ''}` },
    { id: 'itens', rotulo: `Orçamentos, contratos e OS${p?.itens.length ? ` (${p.itens.length})` : ''}` },
    { id: 'documentos', rotulo: 'Documentos' },
    { id: 'financeiro', rotulo: 'Financeiro' },
    { id: 'dados', rotulo: 'Dados' },
  ]);
  /** A ação principal: começar ou concluir (as outras mudanças de situação vão para o menu "…"). */
  const principal = $derived(p?.proximas.find((x) => x === 'em_andamento' || x === 'concluido') ?? null);
</script>

<div class="w-full space-y-4 px-6 py-5">
  {#if !p || !dados}
    <Carregando />
  {:else}
    {@const r = p.resumo}
    <!-- F3-R01/F3-R02: o cabeçalho comum das fichas, com a barra de etapas -->
    <CabecalhoFicha caminho={caminhoDoItem({ id: r.dados.parceiro_id, nome: r.parceiro_nome }, null, r.codigo)}
      codigo={r.codigo} titulo={r.dados.titulo}
      situacao={r.arquivado ? { texto: 'arquivado', tom: 'cinza' } : r.atrasado ? { texto: 'atrasado', tom: 'vermelho' } : { texto: STATUS[r.status][0], tom: STATUS[r.status][1] }}
      principal={principal && !r.arquivado ? { rotulo: rotuloAcao(r.status, principal), acao: () => { mudar = principal; motivo = ''; } } : undefined}
      acoes={r.arquivado ? [{ rotulo: 'Desarquivar', acao: () => trocarArquivado(false) }] : [
        ...p.proximas.filter((x) => x !== principal).map((x) => ({ rotulo: rotuloAcao(r.status, x), perigo: x === 'cancelado', acao: () => { mudar = x; motivo = ''; } })),
        { rotulo: 'Arquivar', perigo: true, acao: () => (arquivar = true) },
      ]}>
      {#snippet botoes()}
        {#if !r.arquivado}
          <button class="btn btn-fantasma {estrela ? 'text-alerta' : 'text-texto-3'}" onclick={trocarEstrela}
            aria-pressed={estrela} title={estrela ? 'Soltar do Hoje' : 'Fixar no Hoje'} aria-label={estrela ? 'Soltar do Hoje' : 'Fixar no Hoje'}>{estrela ? '★' : '☆'}</button>
        {/if}
      {/snippet}
      {#snippet abaixo()}{@const b = barraProjeto(r.status)}<BarraEtapas etapas={b.etapas} atual={b.atual} fora={b.fora} />{/snippet}
    </CabecalhoFicha>
    {#if p.motivo && (r.status === 'pausado' || r.status === 'cancelado')}
      <p class="rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-[12px] text-alerta">{STATUS[r.status][0]} em {dataBr(String(p.motivo.em ?? ''))}: {p.motivo.motivo}</p>
    {/if}

    <Abas abas={abas} bind:atual={aba} />

    {#if aba === 'resumo'}
      <!-- F3-R06: o Resumo só de leitura; a ficha editável fica na aba Dados -->
      <ResumoProjeto projeto={p} {versao} onaba={(x) => (aba = x)} />
    {:else if aba === 'cronograma'}
      <Cronograma projeto={p} onmudou={mostrar} />
    {:else if aba === 'itens'}
      <Itens projeto={p} onmudou={mostrar} />
    {:else if aba === 'documentos'}
      <DocumentosDe alvo="projeto" id={r.id} nome={`${r.codigo} · ${r.dados.titulo}`} />
    {:else if aba === 'financeiro'}
      <Financeiro projeto={p} />
    {:else}
      <section class="card">
        <div class="card-titulo">Dados do projeto</div>
        <div class="p-4">
          <Ficha bind:dados {erros} />
          <div class="mt-3 flex justify-end"><button class="btn btn-primario" disabled={!mudou || fechado} onclick={gravar}>Gravar a ficha</button></div>
        </div>
      </section>
    {/if}
  {/if}
</div>

<Modal bind:aberto={() => mudar !== null, (v) => { if (!v) mudar = null; }} titulo={mudar && p ? `${rotuloAcao(p.resumo.status, mudar)} o projeto` : ''} onenviar={confirmarSituacao}>
  {#if mudar === 'concluido'}
    <Campo rotulo="Entregue em"><input class="input" type="date" bind:value={entregue} /></Campo>
  {:else if mudar === 'pausado' || mudar === 'cancelado'}
    <Campo rotulo="Motivo" obrigatorio><textarea class="input" rows="3" bind:value={motivo} placeholder={mudar === 'pausado' ? 'Ex.: cliente sem acesso à caldeira até dia 10' : ''}></textarea></Campo>
  {:else}
    <p class="text-[13px]">O projeto fica {mudar ? STATUS[mudar][0] : ''}.</p>
  {/if}
  {#snippet rodape()}
    <button class="btn" onclick={() => (mudar = null)}>Voltar</button>
    <button class="btn btn-primario" onclick={confirmarSituacao}>Confirmar</button>
  {/snippet}
</Modal>
<Confirmar bind:aberto={arquivar} titulo="Arquivar o projeto?" texto="Ele sai das listas e do Hoje. Nada é apagado: os orçamentos, contratos, OS e documentos continuam onde estão, e dá para desarquivar." rotulo="Arquivar" onconfirmar={() => trocarArquivado(true)} />
