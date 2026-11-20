<script lang="ts">
  // A ficha da proposta. Desde a 2.43 (F4-R05, docs/acabamento/fase-4.md): o cabeçalho e a barra de
  // etapas da fase 3, e fora do rascunho tudo abre só para ler (os campos ficam com jeito de texto,
  // `.so-leitura`). A ação principal muda com a situação: Enviar (rascunho), Registrar o aceite
  // (enviada, com "Registrar a recusa" ao lado), Gerar revisão (recusada ou expirada).
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import AceiteProposta from '../AceiteProposta.svelte';
  import OpcoesProposta from '../OpcoesProposta.svelte';
  import InicioProposta from '../InicioProposta.svelte';
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import type { ItemProposta, ModeloProposta, MotivoPerda, OpcaoProposta, ParcelaProposta, PropostaCompleta, Secao, Servico } from '$lib/tipos';
  import { CANAIS_ACEITE, CANAIS_DEMANDA, MOTIVOS_REVISAO } from '../proposta';
  import Abas from '$lib/ui/Abas.svelte';
  import EditorSecoes from '../EditorSecoes.svelte';
  import EditorParcelas from '../EditorParcelas.svelte';
  import ComposicaoPreco from '../ComposicaoPreco.svelte';
  import { data, decimalParaInput, moeda, numero, paraDecimal, rotulo, STATUS_PROPOSTA, tom } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import CampoValor from '$lib/ui/CampoValor.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Icone from '$lib/ui/Icone.svelte';
  import { erpLigado } from '../erp';
  import BarraEtapas from '$lib/ui/ficha/BarraEtapas.svelte';
  import CabecalhoFicha, { type AcaoFicha } from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import FormPerda from '../FormPerda.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';

  let { id }: { id: number } = $props();
  let pc = $state<PropostaCompleta | null>(null);

  let servicos = $state<Servico[]>([]);
  let html = $state('');
  let quadro: HTMLIFrameElement | undefined = $state();

  // dados gerais e o documento (2.9)
  let geral = $state({ validade: '', condicoes_pagamento: '', prazo_execucao: '', observacoes: '' });
  let secoes = $state<Secao[]>([]);
  let parcelas = $state<ParcelaProposta[]>([]);
  let mostrarItens = $state(true);
  let opcoes = $state<OpcaoProposta[]>([]);
  let pacotesDe = $state<Servico | null>(null);
  let confirmarPacotes = $state(false);
  let desconto = $state<string | null>(null);
  let geralSujo = $state(false);
  let aba = $state('documento');
  let modelos = $state<ModeloProposta[]>([]);
  let modeloEscolhido = $state('');
  let demanda = $state({ canal: '', data: '', resumo: '' });
  let demandaSuja = $state(false);
  let revisaoAberta = $state(false);
  let revisao = $state({ motivo: 'desconto', nota: '' });
  let salvarModeloAberto = $state(false);
  let nomeModelo = $state('');

  // item em edição
  let itemAberto = $state(false);
  let itemId = $state<number | null>(null);
  let item = $state({ servico_id: '', descricao: '', qtd: '1', valor_unitario: null as string | null, opcao: '' });

  let aceiteAberto = $state(false);
  let recusaAberta = $state(false);
  let perdaMotivo = $state(false);
  let confirmarEnvio = $state(false);

  async function carregar() {
    try {
      pc = await chamar('proposta_ver', { id });
      const p = pc.proposta;
      geral = { validade: p.validade ?? '', condicoes_pagamento: p.condicoes_pagamento ?? '', prazo_execucao: p.prazo_execucao ?? '', observacoes: p.observacoes ?? '' };
      copiarDocumento(p);
      demanda = { canal: p.demanda_canal ?? '', data: p.demanda_data ?? '', resumo: p.demanda_resumo ?? '' };
      demandaSuja = false;
      atualizarPrevia();
    } catch (e) {
      tratarErro(e);
    }
  }
  async function atualizarPrevia() {
    try {
      html = (await chamar('proposta_html', { id })).html;
    } catch {
      html = '';
    }
  }
  function copiarDocumento(p: PropostaCompleta['proposta']) {
    secoes = structuredClone($state.snapshot(p.secoes));
    parcelas = structuredClone($state.snapshot(p.parcelas));
    mostrarItens = p.mostrar_itens;
    opcoes = structuredClone($state.snapshot(p.opcoes));
    desconto = Number(p.desconto) > 0 ? p.desconto : null;
    geralSujo = false;
  }
  // 2.44 (F5-R04): o Eng ERP ligado é o dono do preço
  let comErp = $state(false);
  onMount(async () => (comErp = await erpLigado()));
  onMount(() => {
    carregar();
    chamar('servico_listar').then((s) => (servicos = s)).catch(() => {});
    chamar('proposta_modelos').then((m) => (modelos = m)).catch(() => {});
  });
  $effect(() => aoNovo(() => { if (pc?.editavel) abrirItem(null); }));

  function aplicar(r: PropostaCompleta | null) {
    if (r) {
      pc = r;
      atualizarPrevia();
    }
  }

  const vazio = (v: unknown) => v == null || String(v).trim() === '';
  async function salvarGeral() {
    const dados = {
      ...geral,
      validade: geral.validade || null,
      secoes,
      parcelas: parcelas.map((x) => ({ ...x, percentual: vazio(x.percentual) ? null : String(x.percentual), valor: vazio(x.valor) ? null : String(x.valor), quando: x.quando || null })),
      mostrar_itens: mostrarItens,
      desconto: desconto ?? '0',
      opcoes: opcoes.map((o) => ({ ...o, nome: o.nome.trim(), descricao: o.descricao?.trim() || null })),
    };
    const r = await executar('proposta_editar', { id, dados }, 'Proposta salva');
    if (r) { aplicar(r); copiarDocumento(r.proposta); }
  }
  async function aplicarModelo() {
    if (!modeloEscolhido) return;
    if (secoes.length && !confirm('Trocar as seções e as condições pelas do modelo?')) return;
    const r = await executar('proposta_aplicar_modelo', { id, modelo_id: Number(modeloEscolhido) }, 'Modelo aplicado');
    if (r) { aplicar(r); copiarDocumento(r.proposta); modeloEscolhido = ''; }
  }
  async function salvarComoModelo() {
    if (geralSujo) await salvarGeral();
    const servico = pc?.itens.find((i) => i.servico_id)?.servico_id ?? null;
    const r = await executar('proposta_salvar_modelo', { id, nome: nomeModelo, servico_id: servico }, 'Modelo salvo');
    if (r) { modelos = r; salvarModeloAberto = false; nomeModelo = ''; }
  }
  const formSalvarComoModelo = new Formulario(salvarComoModelo);
  async function salvarDemanda() {
    const r = await executar('proposta_demanda', { id, dados: { canal: demanda.canal || null, data: demanda.data || null, resumo: demanda.resumo || null } }, 'Salvo');
    if (r) { demandaSuja = false; aplicar(r); }
  }

  function abrirItem(it: ItemProposta | null) {
    itemId = it?.id ?? null;
    item = it
      ? { servico_id: it.servico_id ? String(it.servico_id) : '', descricao: it.descricao, qtd: decimalParaInput(it.qtd, 0), valor_unitario: it.valor_unitario, opcao: it.opcao ? String(it.opcao) : '' }
      : { servico_id: '', descricao: '', qtd: '1', valor_unitario: null, opcao: '' };
    itemAberto = true;
  }
  function escolherServico() {
    const s = servicos.find((x) => String(x.id) === item.servico_id);
    if (!s) return;
    if (!item.descricao) item.descricao = s.descricao_padrao ?? s.nome;
    if (!item.valor_unitario || Number(item.valor_unitario) === 0) item.valor_unitario = s.preco_base;
  }
  async function salvarItem() {
    const qtd = paraDecimal(item.qtd);
    if (!qtd) { toast.erro('Quantidade inválida'); return; }
    const r = await executar('proposta_item_salvar', {
      id, item_id: itemId,
      dados: { servico_id: item.servico_id ? Number(item.servico_id) : null, descricao: item.descricao, qtd, valor_unitario: item.valor_unitario, opcao: item.opcao ? Number(item.opcao) : null },
    });
    if (r) { itemAberto = false; aplicar(r); }
  }
  const formSalvarItem = new Formulario(salvarItem);
  async function removerItem(it: ItemProposta) {
    aplicar(await executar('proposta_item_remover', { id, item_id: it.id }, 'Item removido'));
  }

  async function montarPacotes() {
    const s = pacotesDe;
    if (!s) return;
    if (geralSujo) await salvarGeral();
    const r = await executar('proposta_opcoes_dos_pacotes', { id, servico_id: s.id }, 'Opções montadas pelos pacotes');
    if (r) { aplicar(r); copiarDocumento(r.proposta); }
  }
  const comPacotes = $derived(
    servicos.filter((s) => s.pacotes.length >= 2 && (pc?.itens.some((i) => i.servico_id === s.id) ?? false)),
  );
  const nomeOpcao = (k: number | null) => (k ? `${k}. ${pc?.proposta.opcoes[k - 1]?.nome ?? ''}` : 'Todas');

  async function enviar() {
    if (geralSujo) await salvarGeral();
    aplicar(await executar('proposta_enviar', { id }, 'Proposta marcada como enviada'));
  }
  async function revisar() {
    const r = await executar('proposta_revisar', { id, motivo: revisao.motivo || null, nota: revisao.nota || null }, 'Nova revisão criada');
    if (r) { revisaoAberta = false; ir(`/propostas/${r.proposta.id}`); }
  }
  const formRevisar = new Formulario(revisar);
  async function recusar(motivo: MotivoPerda) {
    aplicar(await executar('proposta_recusar', { id, motivo }, 'Proposta recusada'));
  }
  async function recusarSemPerder() {
    aplicar(await executar('proposta_recusar', { id }, 'Proposta recusada; oportunidade segue aberta'));
  }

  /** O caminho normal da proposta; recusada e expirada ficam fora em vermelho, substituída em cinza. */
  const ETAPAS = [{ id: 'rascunho', rotulo: 'Rascunho' }, { id: 'enviada', rotulo: 'Enviada' }, { id: 'aceita', rotulo: 'Aceita' }];
  function foraDe(s: string): { rotulo: string; tom: 'vermelho' | 'cinza' } | undefined {
    if (s === 'recusada' || s === 'expirada') return { rotulo: rotulo(STATUS_PROPOSTA, s), tom: 'vermelho' };
    if (s === 'substituida') return { rotulo: rotulo(STATUS_PROPOSTA, s), tom: 'cinza' };
    return undefined;
  }
  /** A ação principal pela situação (F4-R05). */
  function principalDe(s: string): AcaoFicha | undefined {
    if (s === 'rascunho') return { rotulo: 'Enviar', acao: () => (confirmarEnvio = true) };
    if (s === 'enviada') return { rotulo: 'Registrar o aceite', acao: () => (aceiteAberto = true) };
    if (s === 'recusada' || s === 'expirada') return { rotulo: 'Gerar revisão', acao: () => (revisaoAberta = true) };
    return undefined;
  }

  function imprimir() {
    const w = quadro?.contentWindow;
    if (!w) return;
    w.focus();
    w.print();
  }
</script>

<div class="w-full px-6 py-5">
  {#if !pc}
    <Carregando />
  {:else}
    {@const p = pc.proposta}
    <CabecalhoFicha
      caminho={[{ rotulo: 'Empresas', href: '#/empresas' }, { rotulo: p.empresa_nome ?? 'Empresa', href: `#/empresas/${p.empresa_id}` },
        { rotulo: p.oportunidade_codigo, href: `#/oportunidades/${p.oportunidade_id}` }, { rotulo: `${p.codigo} Rev.${p.revisao}` }]}
      codigo={`${p.codigo} · Rev.${p.revisao}`} titulo={p.titulo} situacao={{ texto: rotulo(STATUS_PROPOSTA, p.status), tom: tom(p.status) }}
      principal={principalDe(p.status)}
      acoes={p.status === 'enviada' ? [{ rotulo: 'Gerar revisão', acao: () => (revisaoAberta = true) }] : []}>
      {#snippet detalhe()}
        <span class="font-medium tabular-nums">{moeda(p.total)}</span>
        {#if p.validade}<span>validade {data(p.validade)}</span>{/if}
        {#if p.enviada_em}<span>enviada em {data(p.enviada_em)}</span>{/if}
      {/snippet}
      {#snippet botoes()}
        <button class="btn" onclick={imprimir}><Icone nome="imprimir" tamanho={14} />Imprimir / PDF</button>
        {#if p.status === 'enviada'}<button class="btn btn-perigo" onclick={() => (recusaAberta = true)}>Registrar a recusa</button>{/if}
      {/snippet}
      {#snippet abaixo()}<BarraEtapas etapas={ETAPAS} atual={p.status} fora={foraDe(p.status)} />{/snippet}
    </CabecalhoFicha>

    {#if !pc.editavel && p.status !== 'aceita'}
      <div class="mb-4 rounded-[2px] border border-borda bg-superficie-2 px-3 py-2 text-[13px] text-texto-2">
        Esta revisão está congelada ({rotulo(STATUS_PROPOSTA, p.status).toLowerCase()}). Para mudar valores ou escopo, gere uma nova revisão.
      </div>
    {/if}

    <!-- fora do rascunho, os campos desligados ficam com jeito de texto (app.css, .so-leitura) -->
    <div class="grid gap-4 xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]" class:so-leitura={!pc.editavel}>
      <div class="flex min-w-0 flex-col gap-4">
        {#if p.status === 'aceita' && pc.inicio}<InicioProposta {pc} onsalvo={aplicar} />{/if}
        <!-- 2.44 (F5-R04): com o Eng ERP ligado, o preço é de lá: a composição sai -->
        <Abas bind:atual={aba} abas={[
          { id: 'documento', rotulo: 'Documento' },
          ...(comErp ? [] : [{ id: 'preco', rotulo: 'Composição do preço' }]),
          { id: 'negociacao', rotulo: 'Negociação', contagem: pc.revisoes.length },
        ]} />
        {#if aba === 'documento'}
          {#if pc.editavel && geralSujo}
            <div class="sticky top-0 z-10 flex items-center justify-between rounded-[2px] border border-acento/40 bg-superficie px-3 py-2 text-[13px]">
              Alterações não salvas no documento <button class="btn btn-primario btn-sm" onclick={salvarGeral}>Salvar</button>
            </div>
          {/if}
          <section class="card">
            <div class="card-titulo">Seções do documento
              {#if pc.editavel}
                <span class="flex items-center gap-1 font-normal">
                  <select class="input h-7 w-48" bind:value={modeloEscolhido}>
                    <option value="">— modelo —</option>
                    {#each modelos as m (m.id)}<option value={String(m.id)}>{m.nome}{m.servico_nome ? ` (${m.servico_nome})` : ''}{m.padrao ? ' ★' : ''}</option>{/each}
                  </select>
                  <button class="btn btn-sm" disabled={!modeloEscolhido} onclick={aplicarModelo}>Aplicar</button>
                  <button class="btn btn-fantasma btn-sm" onclick={() => (salvarModeloAberto = true)}>Salvar como modelo</button>
                </span>
              {/if}
            </div>
            <EditorSecoes bind:secoes editavel={pc.editavel} onmudou={() => (geralSujo = true)} />
          </section>

          <section class="card">
            <div class="card-titulo">Itens e valor <span class="font-normal">{p.opcoes.length ? 'Total da recomendada' : 'Total'} <b class="ml-1 text-[15px] tabular-nums">{moeda(p.total)}</b></span></div>
            <table class="tabela">
              <thead><tr><th>Descrição</th>{#if p.opcoes.length}<th>Opção</th>{/if}<th class="num">Qtd</th><th class="num">Unitário</th><th class="num">Subtotal</th>{#if pc.editavel}<th></th>{/if}</tr></thead>
              <tbody>
                {#each pc.itens as it (it.id)}
                  <tr>
                    <td><div class="whitespace-pre-line">{it.descricao}</div>{#if it.servico_nome}<div class="text-[11px] text-texto-3">{it.servico_nome}</div>{/if}</td>
                    {#if p.opcoes.length}<td class="whitespace-nowrap text-[12px] {it.opcao ? '' : 'text-texto-3'}">{nomeOpcao(it.opcao)}</td>{/if}
                    <td class="num">{numero(it.qtd)}</td>
                    <td class="num">{moeda(it.valor_unitario)}</td>
                    <td class="num font-medium">{moeda(it.subtotal)}</td>
                    {#if pc.editavel}
                      <td class="num whitespace-nowrap">
                        <button class="btn btn-fantasma btn-sm" onclick={() => abrirItem(it)}>Editar</button>
                        <button class="btn btn-fantasma btn-sm text-perigo" aria-label="Remover" onclick={() => removerItem(it)}><Icone nome="lixo" tamanho={13} /></button>
                      </td>
                    {/if}
                  </tr>
                {:else}
                  <tr><td colspan="6" class="py-6 text-center text-texto-3">Nenhum item. Adicione serviços do catálogo.</td></tr>
                {/each}
              </tbody>
            </table>
            <div class="flex flex-wrap items-end gap-4 border-t border-borda p-3">
              {#if pc.editavel}<button class="btn btn-sm" onclick={() => abrirItem(null)}><Icone nome="mais" tamanho={13} />Adicionar item <span class="kbd">N</span></button>{/if}
              <label class="flex items-center gap-2 text-[13px]"><input type="checkbox" class="accent-[var(--acento)]" disabled={!pc.editavel} bind:checked={mostrarItens} onchange={() => (geralSujo = true)} />Mostrar os itens com preço no documento</label>
              <label class="ml-auto flex items-center gap-2 text-[13px]">Desconto <span class="w-36"><CampoValor bind:valor={desconto} desligado={!pc.editavel} /></span></label>
            </div>
            {#if Number(p.desconto) > 0}<p class="px-3 pb-3 text-right text-[12px] text-texto-3">Soma dos itens{p.opcoes.length ? ' (recomendada)' : ''} {moeda(pc.soma_itens)} − desconto {moeda(p.desconto)}</p>{/if}
            <OpcoesProposta bind:opcoes totais={pc.opcoes} editavel={pc.editavel} servicosComPacotes={comPacotes} onmudou={() => (geralSujo = true)} onpacotes={(s) => { pacotesDe = s; confirmarPacotes = true; }} />
          </section>

          <section class="card">
            <div class="card-titulo">Pagamento</div>
            <EditorParcelas bind:parcelas total={Number(p.total)} editavel={pc.editavel} onmudou={() => (geralSujo = true)} />
          </section>

          <section class="card">
            <div class="card-titulo">Condições</div>
            <div class="grade-form p-4">
              <Campo rotulo="Validade"><input class="input" type="date" disabled={!pc.editavel} bind:value={geral.validade} oninput={() => (geralSujo = true)} /></Campo>
              <Campo rotulo="Prazo de execução"><input class="input" disabled={!pc.editavel} bind:value={geral.prazo_execucao} oninput={() => (geralSujo = true)} placeholder="Ex.: 10 dias úteis após aceite" /></Campo>
              <Campo rotulo="Condições de pagamento (texto)" classe="inteiro" dica="Sai abaixo das parcelas (ou sozinho, se não houver parcelas)"><input class="input" disabled={!pc.editavel} bind:value={geral.condicoes_pagamento} oninput={() => (geralSujo = true)} /></Campo>
              <Campo rotulo="Observações" classe="inteiro"><textarea class="input" rows="3" disabled={!pc.editavel} bind:value={geral.observacoes} oninput={() => (geralSujo = true)}></textarea></Campo>
            </div>
          </section>
        {:else if aba === 'preco'}
          <section class="card"><ComposicaoPreco {pc} onsalvo={aplicar} /></section>
        {:else}
          <section class="card">
            <div class="card-titulo">De onde veio o pedido {#if demandaSuja}<button class="btn btn-primario btn-sm" onclick={salvarDemanda}>Salvar</button>{/if}</div>
            <div class="grade-form p-4">
              <Campo rotulo="Como chegou">
                <select class="input" bind:value={demanda.canal} onchange={() => (demandaSuja = true)}>
                  <option value="">—</option>
                  {#each Object.entries(CANAIS_DEMANDA) as [k, v] (k)}<option value={k}>{v}</option>{/each}
                </select>
              </Campo>
              <Campo rotulo="Quando"><input class="input" type="date" bind:value={demanda.data} oninput={() => (demandaSuja = true)} /></Campo>
              <Campo rotulo="O que o cliente pediu" classe="inteiro"><textarea class="input" rows="4" bind:value={demanda.resumo} oninput={() => (demandaSuja = true)} placeholder="Resumo da conversa, da visita ou da reunião"></textarea></Campo>
            </div>
          </section>
          <section class="card">
            <div class="card-titulo">Revisões e negociação</div>
            <table class="tabela">
              <thead><tr><th>Rev.</th><th>Situação</th><th>Motivo</th><th class="num">Total</th><th class="num">Diferença</th></tr></thead>
              <tbody>
                {#each pc.revisoes as r, k (r.id)}
                  {@const ant = pc.revisoes[k + 1]}
                  {@const dif = ant ? Number(r.total) - Number(ant.total) : 0}
                  <tr class="{r.id === id ? 'bg-acento-suave' : ''}">
                    <td><a class="link font-mono" href="#/propostas/{r.id}">R{String(r.revisao).padStart(2, '0')}</a></td>
                    <td><Badge texto={rotulo(STATUS_PROPOSTA, r.status)} tom={tom(r.status)} /></td>
                    <td class="text-[12px]">{r.motivo_revisao ? MOTIVOS_REVISAO[r.motivo_revisao] : r.revisao === 0 ? 'Proposta inicial' : '—'}{#if r.nota_revisao}<div class="text-texto-3">{r.nota_revisao}</div>{/if}</td>
                    <td class="num font-mono">{moeda(r.total)}</td>
                    <td class="num font-mono {dif < 0 ? 'text-alerta' : dif > 0 ? 'text-ok' : 'text-texto-3'}">{ant ? `${dif > 0 ? '+' : ''}${moeda(dif)} (${((dif / Number(ant.total || 1)) * 100).toLocaleString('pt-BR', { maximumFractionDigits: 1 })}%)` : '—'}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </section>
          {#if p.status === 'aceita'}
            <section class="card p-4 text-[13px]">
              <div class="rotulo">Aceite</div>
              Aceita {p.aceite_em ? 'em ' + data(p.aceite_em) : ''} — {p.aceite_canal ? CANAIS_ACEITE[p.aceite_canal] : 'canal não informado'}{p.aceite_por ? ', por ' + p.aceite_por : ''}{p.aceite_referencia ? ' · ref. ' + p.aceite_referencia : ''}.
              {#if p.aceite_valor}<div>Valor fechado: <b>{moeda(p.aceite_valor)}</b>{Number(p.aceite_valor) !== Number(p.total) ? ` (proposta: ${moeda(p.total)})` : ''}</div>{/if}
              {#if p.aceite_obs}<div class="mt-1 whitespace-pre-line text-texto-2">{p.aceite_obs}</div>{/if}
            </section>
          {/if}
        {/if}
      </div>

      <section class="card flex flex-col overflow-hidden xl:sticky xl:top-4 xl:self-start">
        <div class="card-titulo">Prévia do documento <span class="font-normal text-texto-3">“Imprimir / PDF” → Salvar como PDF</span></div>
        <iframe bind:this={quadro} title="Prévia da proposta" class="w-full bg-white" style="height: calc(100vh - 210px); min-height: 520px" srcdoc={html}></iframe>
      </section>
    </div>

    <FormModal bind:aberto={itemAberto} titulo={itemId ? 'Editar item' : 'Adicionar item'} form={formSalvarItem} rotulo="Salvar item" classe="">
      <div class="grade-form">
        <Campo rotulo="Serviço do catálogo" classe="inteiro">
          <select class="input" bind:value={item.servico_id} onchange={escolherServico}>
            <option value="">— escolha o serviço do catálogo —</option>
            {#each servicos as s (s.id)}<option value={String(s.id)}>{s.nome}</option>{/each}
          </select>
        </Campo>
        {#if servicos.find((x) => String(x.id) === item.servico_id)?.pacotes.length}
          <div class="inteiro">
            <span class="rotulo">Pacotes prontos</span>
            <div class="flex flex-wrap gap-1.5">
              {#each servicos.find((x) => String(x.id) === item.servico_id)?.pacotes ?? [] as pk, i (i)}
                <button type="button" class="btn btn-sm" onclick={() => {
                  const s = servicos.find((x) => String(x.id) === item.servico_id);
                  item.descricao = `${s?.nome ?? ''} — pacote ${pk.nome}${pk.escopo ? `\n${pk.escopo}` : ''}${pk.prazo_dias ? `\nPrazo: ${pk.prazo_dias} dias` : ''}`;
                  item.valor_unitario = pk.preco;
                }}>{pk.nome} · {moeda(pk.preco)}</button>
              {/each}
            </div>
          </div>
        {/if}
        <Campo rotulo="Descrição" classe="inteiro"><textarea class="input" rows="4" bind:value={item.descricao}></textarea></Campo>
        {#if pc.proposta.opcoes.length}
          <Campo rotulo="Em qual opção" classe="inteiro" dica="Em todas: entra no total de cada opção">
            <select class="input" bind:value={item.opcao}>
              <option value="">Em todas as opções</option>
              {#each pc.proposta.opcoes as o, k (k)}<option value={String(k + 1)}>Só na opção {k + 1}: {o.nome}</option>{/each}
            </select>
          </Campo>
        {/if}
        <Campo rotulo="Quantidade"><input class="input num" inputmode="decimal" bind:value={item.qtd} /></Campo>
        <Campo rotulo="Valor unitário"><CampoValor bind:valor={item.valor_unitario} /></Campo>
        <p class="inteiro text-right text-[13px] text-texto-2">Subtotal: <b class="text-texto">{moeda(Number(paraDecimal(item.qtd) ?? 0) * Number(item.valor_unitario ?? 0))}</b></p>
      </div>
        </FormModal>

    <AceiteProposta bind:aberto={aceiteAberto} propostaId={id} onfeito={() => carregar()} />

    <FormModal bind:aberto={revisaoAberta} titulo="Nova revisão" largura="max-w-md" form={formRevisar} rotulo="Gerar revisão" classe="">
      <p class="mb-3 text-[13px] text-texto-2">A revisão atual fica congelada e a nova nasce como rascunho, com o mesmo documento.</p>
      <Campo rotulo="Por quê">
        <select class="input" bind:value={revisao.motivo}>{#each Object.entries(MOTIVOS_REVISAO) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
      </Campo>
      <Campo rotulo="Detalhe"><input class="input" bind:value={revisao.nota} placeholder="Ex.: cliente pediu 10% de desconto" /></Campo>
        </FormModal>

    <FormModal bind:aberto={salvarModeloAberto} titulo="Salvar como modelo" largura="max-w-sm" form={formSalvarComoModelo} classe="" podeSalvar={!(!nomeModelo.trim())}>
      <Campo rotulo="Nome do modelo"><input class="input" bind:value={nomeModelo} placeholder="Ex.: Rigging industrial" /></Campo>
      <p class="mt-2 text-[12px] text-texto-3">Guarda as seções, as parcelas e as condições. Propostas novas do mesmo serviço já nascem com ele.</p>
        </FormModal>

    <Modal bind:aberto={recusaAberta} titulo="Proposta recusada" largura="max-w-sm">
      <p class="text-[13px] text-texto-2">O cliente recusou de vez, ou ainda dá para negociar uma nova revisão?</p>
      {#snippet rodape()}
        <button class="btn" onclick={() => { recusaAberta = false; recusarSemPerder(); }}>Ainda negociando</button>
        <button class="btn btn-perigo" onclick={() => { recusaAberta = false; perdaMotivo = true; }}>Perdemos</button>
      {/snippet}
    </Modal>
    <FormPerda bind:aberto={perdaMotivo} titulo="Por que perdemos?" onconfirmar={recusar} />
    <Confirmar bind:aberto={confirmarPacotes} titulo="Montar as opções pelos pacotes?" rotulo="Montar opções"
      texto={`Cada pacote de ${pacotesDe?.nome ?? ''} vira uma opção com o seu item. O item comum desse serviço e os itens de opções anteriores saem da proposta (ficam guardados).`}
      onconfirmar={montarPacotes} />
    <Confirmar bind:aberto={confirmarEnvio} titulo="Marcar como enviada?" rotulo="Marcar como enviada"
      texto="Depois de enviada, esta revisão fica congelada. Alterações exigem uma nova revisão." onconfirmar={enviar} />
  {/if}
</div>

