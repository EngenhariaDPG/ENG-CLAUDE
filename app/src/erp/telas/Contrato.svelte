<script lang="ts">
  // Um contrato. Rascunho (`id` vazio = novo; `orcamento` = montado do orçamento aceito): cliente,
  // vigência, escopo, pagamento, reajuste e retenções, com a prévia das parcelas acompanhando a
  // edição (`contrato_previa`); "Ativar" grava as parcelas. Ativo: as parcelas, o histórico e as
  // mudanças (aditivo, reajuste, renovação, encerrar) e as ordens de serviço dele (o cronograma do
  // recorrente acompanha cada mudança). As regras ficam em `eng-erp-contrato`. F3-R08: fora do rascunho
  // abre só para ler; a ação principal é Ativar (rascunho) ou Fazer aditivo (ativo), o resto no menu.
  import { onMount, untrack } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { Contato, ContratoCompleto, DadosContrato, NovaParcela, ResultadoContrato, ResumoOs, ResumoParceiro, TotaisContrato } from '../gerado/api';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import DocumentoModal from '../ui/DocumentoModal.svelte';
  import AlteracaoModal from './contrato/AlteracaoModal.svelte';
  import EncerrarModal from './contrato/EncerrarModal.svelte';
  import Escopo from './contrato/Escopo.svelte';
  import Pagamento from './contrato/Pagamento.svelte';
  import Parcelas from './contrato/Parcelas.svelte';
  import Totais from './contrato/Totais.svelte';
  import SugestaoTexto from '../ui/SugestaoTexto.svelte';
  import { INDICES, MOTIVOS_FIM, STATUS, TIPOS, porPeriodo, type TipoMudanca } from './contrato/comum';
  import { STATUS as STATUS_OS } from './os/comum';
  import MoverProjeto from '../ui/MoverProjeto.svelte';
  import CabecalhoFicha, { type AcaoFicha } from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import BarraEtapas from '$lib/ui/ficha/BarraEtapas.svelte';
  import { barraContrato } from '../etapas';
  import { caminhoDoItem, contratoEditavel } from '../ficha';
  import type { ResumoProjeto } from '../gerado/api';
  import DocumentosDe from '../ui/DocumentosDe.svelte';

  let { id, orcamento }: { id?: number; orcamento?: number } = $props();

  let c = $state<ContratoCompleto | null>(null);
  /** Faturado × custo das OS até hoje (1.0); só para contrato que já saiu do rascunho. */
  let resultado = $state<ResultadoContrato | null>(null);
  let d = $state<DadosContrato | null>(null);
  let previa = $state<NovaParcela[]>([]);
  let totais = $state<TotaisContrato | null>(null);
  let clientes = $state<ResumoParceiro[]>([]);
  let contatos = $state<Contato[]>([]);
  let documento = $state<{ titulo: string; alteracao: number | null } | null>(null);
  let mudanca = $state<TipoMudanca | null>(null);
  let encerrar = $state(false);
  let confirmar = $state<'ativar' | 'descartar' | null>(null);
  // as ordens de serviço do contrato
  let ordens = $state<ResumoOs[]>([]);
  // o que o Financeiro já recebeu de cada parcela (id → status), quando ele está ligado
  let recebidas = $state<Record<number, string>>({});

  const editavel = $derived(!c || contratoEditavel(c.status));
  // o projeto do contrato (o caminho do alto, F3-R10) e a escolha dele pelo menu de ações
  let projetoAtual = $state<ResumoProjeto | null>(null);
  let moverProjeto = $state(false);
  /** A ação principal da situação (F3-R08). */
  const principal = $derived.by((): AcaoFicha | undefined => {
    if (!c) return { rotulo: form.salvando ? 'Salvando…' : 'Salvar', acao: () => form.enviar(), desligada: form.salvando };
    if (c.status === 'rascunho') return { rotulo: 'Ativar', acao: () => (confirmar = 'ativar') };
    if (c.status === 'ativo') return { rotulo: 'Fazer aditivo', acao: () => (mudanca = 'aditivo') };
    return undefined;
  });
  /** As outras ações, no menu "…". */
  const acoes = $derived.by((): AcaoFicha[] => {
    if (!c) return [];
    const l: AcaoFicha[] = [];
    if (c.status === 'ativo') {
      l.push({ rotulo: 'Nova OS deste contrato', acao: () => ir(`/os/do-contrato/${c!.id}`) });
      if (c.dados.tipo === 'recorrente') {
        l.push({ rotulo: 'Reajuste', acao: () => (mudanca = 'reajuste') });
        l.push({ rotulo: 'Renovar', acao: () => (mudanca = 'renovacao') });
      }
    }
    l.push({ rotulo: projetoAtual ? 'Mover para outro projeto' : 'Ligar a um projeto', acao: () => (moverProjeto = true) });
    if (c.status === 'ativo') l.push({ rotulo: 'Encerrar o contrato…', perigo: true, acao: () => (encerrar = true) });
    if (c.status === 'rascunho') l.push({ rotulo: 'Descartar o rascunho', perigo: true, acao: () => (confirmar = 'descartar') });
    return l;
  });

  onMount(async () => {
    try {
      clientes = await chamar('parceiro_listar', { papel: 'cliente' });
      if (id) aplicar(await chamar('contrato_ver', { id }));
      else if (orcamento) d = await chamar('contrato_do_orcamento', { orcamento_id: orcamento });
      else d = await chamar('contrato_novo');
    } catch (e) {
      tratarErro(e);
    }
  });
  function aplicar(r: ContratoCompleto) {
    c = r;
    chamar('projeto_de', { tipo: 'contrato', id: r.id }).then((x) => (projetoAtual = x), () => {});
    d = $state.snapshot(r.dados);
    previa = r.previa;
    totais = r.totais;
    if (r.status !== 'rascunho') {
      chamar('os_listar', { contrato_id: r.id })
        .then((l) => (ordens = l))
        .catch(() => {});
      chamar('resultado_contrato', { id: r.id })
        .then((x) => (resultado = x))
        .catch(() => {});
      chamar('financeiro_situacao', { chaves: r.parcelas.map((p) => `parcela:${p.id}`) })
        .then((l) => (recebidas = Object.fromEntries(l.map((s) => [Number(s.chave.split(':')[1]), s.status]))))
        .catch(() => {});
    }
  }
  /** Depois de ativar ou mudar o contrato: o cronograma de OS acompanha (gera as que faltam). */
  async function depoisDeMudar(r: ContratoCompleto) {
    await chamar('os_gerar').catch(() => {});
    aplicar(r);
  }

  // os contatos do cliente escolhido
  $effect(() => {
    const p = d?.parceiro_id;
    if (!p) return;
    untrack(async () => {
      try {
        contatos = (await chamar('parceiro_ver', { id: p })).dados.contatos;
      } catch {
        contatos = [];
      }
    });
  });

  // a prévia das parcelas acompanha a edição: pergunta ao servidor 400 ms depois da última mudança
  // (enquanto falta algo obrigatório, fica a última prévia boa)
  let espera: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    // sem cliente não há prévia (o servidor recusaria): espera escolher
    const atual = d && editavel && d.parceiro_id ? JSON.stringify(d) : null;
    if (!atual) return;
    clearTimeout(espera);
    espera = setTimeout(
      () => untrack(() => chamar('contrato_previa', { dados: JSON.parse(atual) }).then((p) => ((previa = p.parcelas), (totais = p.totais))).catch(() => {})),
      400,
    );
  });

  const form = new Formulario(async () => {
    if (!d) return;
    const r = await chamar('contrato_salvar', { id: c?.id ?? null, dados: d });
    toast.ok(c ? 'Contrato salvo' : `Contrato ${r.codigo} criado`);
    if (!c) ir(`/contratos/${r.id}`);
    else aplicar(r);
  });

  /** Salva o rascunho e ativa (grava as parcelas). */
  async function ativar() {
    if (!c) return;
    await form.enviar();
    if (form.erro) return;
    const r = await executar('contrato_ativar', { id: c.id }, 'Contrato ativo: as parcelas foram geradas');
    if (r) await depoisDeMudar(r);
  }
  async function descartar() {
    if (await executar('contrato_arquivar', { id: c!.id }, 'Rascunho descartado')) ir('/contratos');
  }
  /** Muda o tipo: o avulso não tem valor de período. */
  function mudarTipo(t: string) {
    if (!d) return;
    d.tipo = t as DadosContrato['tipo'];
    if (d.tipo === 'avulso') d.valor_periodo = null;
  }
</script>

<!-- ficha só de leitura: os campos desligados ganham o jeito de texto (app.css, .so-leitura) -->
<div class="w-full px-6 py-5" class:so-leitura={!editavel}>
  {#if !d}
    <Carregando />
  {:else}
    {@const cli = clientes.find((x) => x.id === d?.parceiro_id)}
    <CabecalhoFicha
      caminho={c ? caminhoDoItem({ id: d.parceiro_id, nome: c.parceiro_nome }, projetoAtual, c.codigo) : [{ rotulo: 'Contratos', href: '#/contratos' }, { rotulo: 'Novo' }]}
      codigo={c?.codigo} titulo={c ? c.dados.titulo : 'Novo contrato'}
      situacao={c ? { texto: STATUS[c.status][0], tom: STATUS[c.status][1] } : undefined}
      {principal} {acoes}>
      {#snippet detalhe()}
        {#if cli}<span>{cli.nome_fantasia ?? cli.nome}</span>{/if}
        {#if c?.avisos.renovar}<Badge texto="renovar" tom="amarelo" />{/if}
        {#if c?.avisos.reajustar}<Badge texto="reajuste" tom="amarelo" />{/if}
        {#if c?.avisos.vencido}<Badge texto="vigência vencida" tom="vermelho" />{/if}
      {/snippet}
      {#snippet botoes()}
        {#if c}<button class="btn" onclick={() => (documento = { titulo: 'Contrato', alteracao: null })}>Documento</button>{/if}
        {#if c && editavel}<button class="btn" disabled={form.salvando} onclick={form.enviar}>{form.salvando ? 'Salvando…' : 'Salvar'}</button>{/if}
      {/snippet}
      {#snippet abaixo()}{#if c}{@const b = barraContrato(c.status)}<BarraEtapas etapas={b.etapas} atual={b.atual} fora={b.fora} />{/if}{/snippet}
    </CabecalhoFicha>

    {#if d.orcamento_id}
      <div class="mb-3 text-[13px] text-texto-2">Do orçamento <a class="link" href={`#/orcamentos/${d.orcamento_id}`}>{c?.orcamento_codigo ?? 'aceito'}</a>{#if !c}: confira o pagamento e salve.{/if}</div>
    {/if}
    {#if c?.encerramento}
      <div class="mb-3 rounded-[2px] border border-borda bg-superficie-2 px-3 py-2 text-[13px]">
        {c.status === 'cancelado' ? 'Cancelado' : 'Encerrado'} em {dataBr(c.encerramento.em)}: {MOTIVOS_FIM[c.encerramento.motivo]}{c.encerramento.obs ? ` — ${c.encerramento.obs}` : ''}.
      </div>
    {/if}
    {#if c?.status === 'ativo'}
      <div class="mb-3 rounded-[2px] border border-borda bg-superficie-2 px-3 py-2 text-[12px] text-texto-2">
        Contrato ativo: mudanças de valor, prazo ou escopo entram por <b>aditivo</b>{c.dados.tipo === 'recorrente' ? ', reajuste ou renovação' : ''}, e ficam no histórico.
      </div>
    {/if}

    <div class="grid gap-4 lg:grid-cols-[1fr_300px]">
      <div class="space-y-4">
        <fieldset class="card" disabled={!editavel}>
          <div class="grade-form p-4">
            <Campo rotulo="Cliente" obrigatorio erro={form.de('parceiro_id', 'Escolha o cliente')}>
              <select class="input" value={d.parceiro_id ? String(d.parceiro_id) : ''} onchange={(e) => d && ((d.parceiro_id = Number(e.currentTarget.value)), (d.contato_id = null))}>
                <option value="">Escolha…</option>
                {#each clientes as x (x.id)}<option value={String(x.id)}>{x.nome_fantasia ?? x.nome}</option>{/each}
              </select>
            </Campo>
            <Campo rotulo="Contato do cliente" erro={form.de('contato_id', 'Contato de outro cliente')}>
              <select class="input" value={d.contato_id ? String(d.contato_id) : ''} onchange={(e) => d && (d.contato_id = e.currentTarget.value ? Number(e.currentTarget.value) : null)}>
                <option value="">—</option>
                {#each contatos as x (x.id)}<option value={String(x.id)}>{x.nome}{x.cargo ? ` (${x.cargo})` : ''}</option>{/each}
              </select>
            </Campo>
            <Campo rotulo="Título" obrigatorio erro={form.de('titulo', 'Dê um título')} classe="inteiro"><input class="input" bind:value={d.titulo} placeholder="PMOC dos aparelhos do bloco B" /></Campo>
            <Campo rotulo="Tipo" classe="inteiro">
              <select class="input" value={d.tipo} onchange={(e) => mudarTipo(e.currentTarget.value)}>{#each Object.entries(TIPOS) as [k, r] (k)}<option value={k}>{r}</option>{/each}</select>
            </Campo>
            <div class="inteiro grid grid-cols-2 gap-3 sm:grid-cols-4">
              <Campo rotulo="Início" obrigatorio erro={form.de('inicio', 'Informe o início')}><input class="input" type="date" value={d.inicio ?? ''} onchange={(e) => d && (d.inicio = e.currentTarget.value || null)} /></Campo>
              <Campo rotulo={d.tipo === 'recorrente' ? 'Fim da vigência' : 'Prazo previsto'} obrigatorio={d.tipo === 'recorrente'} erro={form.de('fim', 'Depois do início')}>
                <input class="input" type="date" value={d.fim ?? ''} onchange={(e) => d && (d.fim = e.currentTarget.value || null)} />
              </Campo>
              <Campo rotulo="Reajuste anual"><select class="input" bind:value={d.indice_reajuste}>{#each Object.entries(INDICES) as [k, r] (k)}<option value={k}>{r}</option>{/each}</select></Campo>
              <Campo rotulo="Data-base" dica="Vazia = um ano após o início"><input class="input" type="date" disabled={d.indice_reajuste === 'nenhum'} value={d.proximo_reajuste ?? ''} onchange={(e) => d && (d.proximo_reajuste = e.currentTarget.value || null)} /></Campo>
            </div>
            <Campo rotulo="Avisar com (dias)" dica="Antes do fim e do reajuste" erro={form.de('aviso_dias', 'De 0 a 180')}><input class="input" type="number" min="0" max="180" bind:value={d.aviso_dias} /></Campo>
          </div>
        </fieldset>

        <section class="card">
          <div class="card-titulo">Escopo</div>
          <Escopo bind:itens={d.itens} {editavel} />
          {#if form.erro === 'itens'}<p class="px-4 pb-3 text-[12px] text-perigo">Confira os serviços: cada um com o que é e a quantidade.</p>{/if}
        </section>

        <section class="card">
          <div class="card-titulo">Pagamento{d.tipo === 'recorrente' && d.valor_periodo ? ` · ${moeda(d.valor_periodo)} ${porPeriodo(d.periodicidade_meses)}` : ''}</div>
          <Pagamento bind:d {editavel} erro={form.erro} />
        </section>

        <fieldset class="card" disabled={!editavel}>
          <div class="card-titulo">Retenções na nota (%)</div>
          <div class="grid grid-cols-2 gap-3 p-4 sm:grid-cols-4">
            <Campo rotulo="ISS" dica="2 a 5"><input class="input num" inputmode="decimal" value={d.retencoes.iss ?? ''} oninput={(e) => d && (d.retencoes.iss = e.currentTarget.value || null)} /></Campo>
            <Campo rotulo="INSS" dica="11 na cessão de mão de obra"><input class="input num" inputmode="decimal" value={d.retencoes.inss ?? ''} oninput={(e) => d && (d.retencoes.inss = e.currentTarget.value || null)} /></Campo>
            <Campo rotulo="IR" dica="1,5"><input class="input num" inputmode="decimal" value={d.retencoes.ir ?? ''} oninput={(e) => d && (d.retencoes.ir = e.currentTarget.value || null)} /></Campo>
            <Campo rotulo="PIS/COFINS/CSLL" dica="4,65"><input class="input num" inputmode="decimal" value={d.retencoes.pcc ?? ''} oninput={(e) => d && (d.retencoes.pcc = e.currentTarget.value || null)} /></Campo>
          </div>
          {#if form.erro === 'retencoes'}<p class="px-4 pb-3 text-[12px] text-perigo">As retenções somadas ficam abaixo de 50%.</p>{/if}
        </fieldset>

        <fieldset class="card" disabled={!editavel}>
          <div class="grade-form p-4">
            <Campo rotulo="Condições adicionais" dica="Entram como cláusula no documento" classe="inteiro"><textarea class="input" rows="2" value={d.condicoes ?? ''} oninput={(e) => d && (d.condicoes = e.currentTarget.value || null)}></textarea></Campo>
            <Campo rotulo="Observações (só para você)" classe="inteiro"><textarea class="input" rows="2" value={d.observacoes ?? ''} oninput={(e) => d && (d.observacoes = e.currentTarget.value || null)}></textarea></Campo>
          </div>
        </fieldset>

        <section class="card">
          <div class="card-titulo">{c && c.status !== 'rascunho' ? 'Parcelas' : 'Parcelas que a ativação vai gerar'}</div>
          <Parcelas parcelas={c && c.status !== 'rascunho' ? c.parcelas : previa} previa={!c || c.status === 'rascunho'} {recebidas} />
        </section>

        {#if ordens.length}
          <section class="card">
            <div class="card-titulo">Ordens de serviço</div>
            <div class="divide-y divide-borda text-[13px]">
              {#each ordens as o (o.id)}
                <a class="flex items-center gap-3 px-4 py-2 hover:bg-superficie-2" href={`#/os/${o.id}`}>
                  <span class="w-24 shrink-0 text-[12px] {o.atrasada ? 'text-alerta' : 'text-texto-3'}">{o.data_prevista ? dataBr(o.data_prevista) : 'sem data'}</span>
                  <span class="font-mono text-[12px]">{o.codigo}</span>
                  <span class="flex-1">{o.titulo}</span>
                  <Badge texto={STATUS_OS[o.status][0]} tom={STATUS_OS[o.status][1]} />
                </a>
              {/each}
            </div>
          </section>
        {/if}

        {#if c?.alteracoes.length}
          <section class="card">
            <div class="card-titulo">Histórico</div>
            <div class="divide-y divide-borda text-[13px]">
              {#each c.alteracoes as a (a.id)}
                <div class="flex items-center gap-3 px-4 py-2">
                  <span class="w-28 shrink-0 text-[12px] text-texto-3">{dataBr(a.data)}</span>
                  <span class="flex-1">{a.tipo === 'aditivo' ? `Aditivo nº ${a.numero}: ` : ''}{a.descricao}</span>
                  <button class="btn btn-sm" onclick={() => (documento = { titulo: a.tipo === 'aditivo' ? `Termo aditivo nº ${a.numero}` : 'Termo', alteracao: a.id })}>Termo</button>
                </div>
              {/each}
            </div>
          </section>
        {/if}
      </div>

      <aside class="space-y-3 lg:sticky lg:top-4 lg:self-start">
        <Totais {totais} dados={d} rascunho={editavel} />
        <!-- faturado × custo das OS até hoje (1.0): o contrato está dando lucro? -->
        {#if resultado && c && c.status !== 'rascunho'}
          <div class="card px-4 py-3 text-[13px]">
            <div class="mb-2 text-[12px] font-medium text-texto-2">Resultado até hoje</div>
            <div class="flex justify-between"><span>Faturado</span><span class="num">{moeda(resultado.faturado)}</span></div>
            {#if resultado.recebido !== null}<div class="flex justify-between text-texto-2"><span>Recebido</span><span class="num">{moeda(resultado.recebido)}</span></div>{/if}
            <div class="flex justify-between"><span>Custo das OS</span><span class="num">− {moeda(resultado.custo_os)}</span></div>
            <div class="text-[11px] text-texto-3">{resultado.os_total} OS ({resultado.os_concluidas} concluídas) · {Number(resultado.horas).toLocaleString('pt-BR')} h</div>
            <div class="mt-1 flex justify-between border-t border-borda pt-1 font-medium {Number(resultado.resultado) < 0 ? 'text-perigo' : ''}"><span>Resultado</span><span class="num">{moeda(resultado.resultado)}{resultado.margem !== null ? ` · ${Number(resultado.margem).toLocaleString('pt-BR')}%` : ''}</span></div>
          </div>
        {/if}
        <!-- o resumo do contrato salvo, para ler de relance ou mandar ao cliente (0.8) -->
        {#if c}<div class="card px-4 py-3"><div class="mb-2 text-[12px] font-medium text-texto-2">Resumo</div><SugestaoTexto cmd="sugestao_resumo_contrato" id={c.id} rotulo="Resumir o contrato" /></div>{/if}
      </aside>
    </div>
    <!-- os documentos dele: ART, laudos, projetos, o assinado (GED, 1.1) -->
    {#if c}<div class="mt-4"><DocumentosDe alvo="contrato" id={c.id} nome={`${c.codigo} · ${c.parceiro_nome}`} /></div>{/if}
  {/if}
</div>

{#if c}
  <DocumentoModal
    bind:aberto={() => documento !== null, (v) => { if (!v) documento = null; }}
    titulo={documento?.titulo ?? 'Contrato'}
    aviso="Modelo de referência: confira as cláusulas com o seu advogado antes de assinar."
    carregar={() => chamar('contrato_documento', { id: c!.id, alteracao_id: documento?.alteracao ?? null })}
  />
  <MoverProjeto bind:aberto={moverProjeto} tipo="contrato" id={c.id} cliente={c.dados.parceiro_id} atual={projetoAtual} onmudou={(x) => (projetoAtual = x)} />
  <AlteracaoModal bind:aberto={() => mudanca !== null, (v) => { if (!v) mudanca = null; }} tipo={mudanca ?? 'aditivo'} {c} onfeito={depoisDeMudar} />
  <EncerrarModal bind:aberto={encerrar} {c} onfeito={depoisDeMudar} />
{/if}
<Confirmar bind:aberto={() => confirmar === 'descartar', (v) => { if (!v) confirmar = null; }} titulo="Descartar o rascunho?" texto="Ele sai da lista de contratos (nada é apagado)." rotulo="Descartar" perigo onconfirmar={descartar} />
<Confirmar bind:aberto={() => confirmar === 'ativar', (v) => { if (!v) confirmar = null; }} titulo="Ativar o contrato?" texto="As parcelas da lista são gravadas. Depois disso, mudanças só por aditivo, reajuste ou renovação." rotulo="Ativar" onconfirmar={ativar} />
