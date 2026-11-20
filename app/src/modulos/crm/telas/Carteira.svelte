<script lang="ts">
  // Carteira (ADR 0030): o que cada cliente comprou, quando foi entregue, quando vence e o
  // pós-venda. Ações em lote para a seleção ou para todos da aba.
  import ContratosDoErp from '../ContratosDoErp.svelte';
  import { onMount } from 'svelte';
  import { chamar, copiar, executar, tratarErro } from '$lib/api';
  import { ir, rota } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import { ESTAGIOS, data, hojeISO, inteiro, moeda, relativo, rotulo } from '$lib/formato';
  import type { FiltroCarteira, ItemCarteira, OfertaRelacionada, PainelCarteira, ResultadoCarteira, SituacaoItem } from '$lib/tipos';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Kpi from '$lib/ui/Kpi.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import EditarItemCarteira from '../EditarItemCarteira.svelte';

  const SITUACOES: Record<SituacaoItem, string> = {
    a_entregar: 'A entregar', entregue: 'Entregue', renovacao: 'Em renovação', renovado: 'Renovado', nao_renova: 'Não renova',
  };
  const TOM: Record<SituacaoItem, 'cinza' | 'azul' | 'amarelo' | 'verde' | 'vermelho'> = {
    a_entregar: 'cinza', entregue: 'azul', renovacao: 'amarelo', renovado: 'verde', nao_renova: 'vermelho',
  };
  const ABAS: [string, string][] = [
    ['', 'Todos'], ['a_entregar', 'A entregar'], ['vencendo', 'Vencem em 90 dias'], ['vencidos', 'Vencidos'],
    ['renovacao', 'Em renovação'], ['pos_entrega', 'Pós-entrega'], ['renovados', 'Renovados'], ['nao_renova', 'Não renova'],
  ];

  let painel = $state<PainelCarteira | null>(null);
  let itens = $state<ItemCarteira[] | null>(null);
  // `?visao=vencidos` vem do Hoje e do sininho (2.43, F4-R01): a carteira já abre na aba
  let visao = $state(rota.consulta.get('visao') ?? '');
  let texto = $state('');
  let sel = $state<number[]>([]);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const filtro = $derived<FiltroCarteira>({ visao: visao || null, texto: texto || null, dias: 90 });
  const alvo = $derived<FiltroCarteira>(sel.length ? { ...filtro, ids: sel } : filtro);
  const n = $derived(sel.length || (itens?.length ?? 0));

  async function carregar() {
    try {
      [painel, itens] = await Promise.all([chamar('carteira_painel', { dias: 90 }), chamar('carteira_listar', { filtro })]);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  function aba(v: string) {
    visao = v;
    sel = [];
    carregar();
  }
  const buscar = () => { clearTimeout(timer); sel = []; timer = setTimeout(carregar, 250); };
  const contagem = (v: string) => (v ? painel?.visoes.find(([k]) => k === v)?.[1] ?? 0 : null);
  const todosMarcados = $derived(!!itens?.length && itens.every((i) => sel.includes(i.id)));
  const marcarTodos = () => (sel = todosMarcados ? [] : (itens ?? []).map((i) => i.id));
  const marcar = (id: number) => (sel = sel.includes(id) ? sel.filter((x) => x !== id) : [...sel, id]);

  function avisar(r: ResultadoCarteira, acao: string) {
    const fora = r.pulados.length ? ` · ${r.pulados.length} de fora (${r.pulados.slice(0, 2).join('; ')}${r.pulados.length > 2 ? '…' : ''})` : '';
    if (r.feitos) toast.ok(`${acao}: ${inteiro(r.feitos)}${fora}`);
    else toast.erro(`${acao}: nenhum${fora}`);
    sel = [];
    carregar();
  }

  // ---- lote
  let abrirEntrega = $state(false);
  let entregaEm = $state(hojeISO());
  const formEntrega = new Formulario(async () => {
    const r = await chamar('carteira_entregar', { filtro: alvo, em: entregaEm });
    abrirEntrega = false;
    avisar(r, 'Marcados como entregues');
  });
  let confirmarRenovar = $state(false);
  async function renovar() {
    const r = await executar('carteira_renovar', { filtro: alvo });
    if (r) {
      avisar(r, 'Renovações abertas no funil');
      if (r.oportunidades.length === 1) ir(`/oportunidades/${r.oportunidades[0]}`);
    }
  }
  let abrirNaoRenova = $state(false);
  let motivo = $state('');
  const formNaoRenova = new Formulario(async () => {
    const r = await chamar('carteira_nao_renova', { filtro: alvo, motivo: motivo || null });
    abrirNaoRenova = false;
    avisar(r, 'Marcados como "não renova"');
  });
  async function indicacao() {
    const r = await executar('carteira_indicacao', { filtro: alvo });
    if (r) avisar(r, 'Pedido de indicação anotado');
  }

  // ---- edição de um item
  let editando = $state<ItemCarteira | null>(null);

  // ---- ofertas
  async function oferecer(o: OfertaRelacionada) {
    const op = await executar('oportunidade_criar', {
      dados: { empresa_id: o.empresa_id, servico_id: o.servico_id, titulo: `${o.servico_nome} — ${o.empresa_nome}`, valor_estimado: o.preco_base,
        origem_comercial: 'cliente_antigo', origem_detalhe: `Comprou ${o.porque}` },
    }, 'Oportunidade criada no funil');
    if (op) ir(`/oportunidades/${op.id}`);
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4">
    <h1 class="titulo-pagina">Carteira</h1>
    <p class="sub">O que cada cliente comprou, quando foi entregue e quando vence. Venda ganha entra aqui sozinha; marque a entrega e o Eng avisa a renovação, o pedido de avaliação e indicação e os serviços relacionados para oferecer.</p>
  </div>

  {#if painel}
    {@const r = painel.resumo}
    <div class="mb-4 grid grid-cols-2 gap-3 md:grid-cols-4 xl:grid-cols-7">
      <Kpi rotulo="Clientes" valor={inteiro(r.clientes)} />
      <Kpi rotulo="A entregar" valor={inteiro(r.a_entregar)} onclick={() => aba('a_entregar')} />
      <Kpi rotulo="Vencem em 90 dias" valor={inteiro(r.vencendo)} detalhe={moeda(r.valor_vencendo)} tom={r.vencendo ? 'alerta' : 'normal'} onclick={() => aba('vencendo')} />
      <Kpi rotulo="Vencidos sem tratar" valor={inteiro(r.vencidos)} detalhe={moeda(r.valor_vencidos)} tom={r.vencidos ? 'perigo' : 'normal'} onclick={() => aba('vencidos')} />
      <Kpi rotulo="Recorrente por mês" valor={moeda(r.recorrente_mensal)} detalhe={`renovável em 12 meses: ${moeda(r.renovavel_12m)}`} />
      <Kpi rotulo="Renovados (12 meses)" valor={r.venceram_12m ? `${Math.round((100 * r.renovados_12m) / r.venceram_12m)}%` : '—'} detalhe={`${inteiro(r.renovados_12m)} de ${inteiro(r.venceram_12m)} que venceram`} tom={!r.venceram_12m ? 'normal' : r.renovados_12m / r.venceram_12m >= 0.7 ? 'ok' : 'alerta'} />
      <Kpi rotulo="Nota dos clientes" valor={r.nota_media === null ? '—' : r.nota_media.toFixed(1).replace('.', ',')} detalhe={`${r.nps === null ? '' : `NPS ${r.nps} · `}${inteiro(r.pos_entrega)} esperando avaliação`} tom={r.nps === null ? 'normal' : r.nps >= 50 ? 'ok' : r.nps < 0 ? 'perigo' : 'alerta'} onclick={() => aba('pos_entrega')} />
    </div>
  {/if}

  <div class="mb-3 flex flex-wrap gap-1.5">
    {#each ABAS as [k, rot] (k)}
      <button class="rounded-[2px] border px-3 py-1.5 text-[12px] {visao === k ? 'border-acento bg-acento-suave text-acento' : 'border-borda bg-superficie hover:border-acento/40'}" onclick={() => aba(k)}>
        {rot}{#if contagem(k) !== null}<b class="ml-1 tabular-nums">{inteiro(contagem(k))}</b>{/if}
      </button>
    {/each}
  </div>

  <div class="card mb-4">
    <div class="flex flex-wrap items-center gap-3 border-b border-borda px-3 py-2">
      <input class="input max-w-xs" placeholder="Cliente ou serviço…" bind:value={texto} oninput={buscar} />
      <span class="ml-auto text-[12px] text-texto-3">{inteiro(itens?.length ?? 0)} item(ns)</span>
    </div>
    <div class="flex flex-wrap items-center gap-1.5 border-b border-borda bg-superficie-2 px-3 py-2 text-[12px]">
      <span class="mr-1">Para <b>{sel.length ? `${inteiro(sel.length)} selecionado(s)` : `todos os ${inteiro(itens?.length ?? 0)} desta aba`}</b>:</span>
      <button class="btn btn-sm" disabled={!n} onclick={() => { entregaEm = hojeISO(); abrirEntrega = true; }}>Marcar entregue…</button>
      <button class="btn btn-sm" disabled={!n} onclick={() => (confirmarRenovar = true)} title="Cria uma oportunidade de renovação no funil para cada item">Abrir renovação</button>
      <button class="btn btn-sm" disabled={!n} onclick={() => { motivo = ''; abrirNaoRenova = true; }}>Não renova…</button>
      <button class="btn btn-sm" disabled={!n} onclick={indicacao} title="Depois de mandar a mensagem pedindo avaliação e indicação">Indicação pedida</button>
      {#if sel.length}<button class="link ml-auto" onclick={() => (sel = [])}>Limpar seleção</button>{/if}
    </div>
    {#if !itens}
      <Carregando />
    {:else if !itens.length}
      <Vazio titulo="Nada aqui" texto={visao ? 'Nenhum item nesta aba.' : 'Quando uma venda for ganha (aceite da proposta ou oportunidade ganha), os itens aparecem aqui.'} />
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr>
            <th class="w-8"><input type="checkbox" checked={todosMarcados} onchange={marcarTodos} /></th>
            <th>Cliente</th><th>O que foi vendido</th><th>Entregue</th><th>Vence</th><th>Situação</th><th class="num">Valor</th><th class="num">Nota</th>
          </tr></thead>
          <tbody>
            {#each itens as i (i.id)}
              <tr class="clicavel {sel.includes(i.id) ? 'bg-acento-suave' : ''}" onclick={() => (editando = i)}>
                <td onclick={(e) => e.stopPropagation()}><input type="checkbox" checked={sel.includes(i.id)} onchange={() => marcar(i.id)} /></td>
                <td><a class="link" href="#/empresas/{i.empresa_id}" onclick={(e) => e.stopPropagation()}>{i.empresa_nome}</a></td>
                <td>
                  <div class="max-w-md truncate">{i.descricao}</div>
                  <div class="text-[11px] text-texto-3">{i.servico_nome ?? ''}{i.recorrente ? ' · recorrente' : ''} · venda <a class="link" href="#/oportunidades/{i.oportunidade_id}" onclick={(e) => e.stopPropagation()}>{i.oportunidade_codigo}</a></div>
                </td>
                <td class="text-[12px]">{i.entregue_em ? data(i.entregue_em) : '—'}</td>
                <td class="text-[12px]">{#if i.vence_em}{data(i.vence_em)}<div class="text-[11px] {i.vence_em < hojeISO() ? 'text-perigo' : 'text-texto-3'}">{relativo(i.vence_em)}</div>{:else}—{/if}</td>
                <td>
                  <Badge texto={SITUACOES[i.situacao] ?? i.situacao} tom={TOM[i.situacao] ?? 'cinza'} />
                  {#if i.renovacao_id}<div class="text-[11px]"><a class="link" href="#/oportunidades/{i.renovacao_id}" onclick={(e) => e.stopPropagation()}>{i.renovacao_codigo}</a> · {rotulo(ESTAGIOS, i.renovacao_estagio)}</div>{/if}
                  {#if i.motivo}<div class="max-w-[12rem] truncate text-[11px] text-texto-3" title={i.motivo}>{i.motivo}</div>{/if}
                </td>
                <td class="num">{moeda(i.valor)}{#if i.valor_mensal}<div class="text-[11px] text-texto-3">{moeda(i.valor_mensal)}/mês</div>{/if}</td>
                <td class="num">{i.avaliacao ?? (i.indicacao_pedida_em ? 'pedida' : '—')}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </div>

  <!-- 2.44 (F5-R05): os contratos ativos do Eng ERP, só para ler (some sem o ERP) -->
  <ContratosDoErp />

  {#if painel && painel.resumo.avaliacoes}
    {@const r = painel.resumo}
    <section class="card mb-4">
      <div class="card-titulo">Satisfação e depoimentos <span class="font-normal text-texto-3">{inteiro(r.avaliacoes)} avaliação(ões): {inteiro(r.promotores)} recomendam (9–10), {inteiro(r.detratores)} insatisfeitos (0–6){r.nps === null ? '' : ` · NPS ${r.nps}`}</span></div>
      {#if painel.depoimentos.length}
        <ul class="divide-y divide-borda">
          {#each painel.depoimentos as d (d.item_id)}
            <li class="flex items-start gap-3 px-4 py-2 text-[13px]">
              <span class="flex-1">“{d.texto}” <span class="text-texto-3">— {d.empresa_nome}, {d.descricao} · nota {d.nota} · {data(d.em)}</span></span>
              <button class="btn btn-sm" onclick={() => copiar(`“${d.texto}” — ${d.empresa_nome}`)}>Copiar</button>
            </li>
          {/each}
        </ul>
      {:else}
        <p class="px-4 py-3 text-[12px] text-texto-3">Nenhum depoimento autorizado ainda. Na avaliação do item, marque "pode usar como depoimento".</p>
      {/if}
    </section>
  {/if}

  {#if painel?.ofertas.length}
    <section class="card">
      <div class="card-titulo">Para oferecer a quem já é cliente <span class="font-normal text-texto-3">serviços relacionados (Catálogo → relacionados) ao que cada um comprou e ainda não tem</span></div>
      <table class="tabela">
        <thead><tr><th>Cliente</th><th>Oferecer</th><th>Porque comprou</th><th class="num">Preço de tabela</th><th></th></tr></thead>
        <tbody>
          {#each painel.ofertas as o (`${o.empresa_id}-${o.servico_id}`)}
            <tr>
              <td><a class="link" href="#/empresas/{o.empresa_id}">{o.empresa_nome}</a></td>
              <td>{o.servico_nome}</td>
              <td class="text-texto-2">{o.porque}</td>
              <td class="num">{moeda(o.preco_base)}</td>
              <td class="text-right"><button class="btn btn-sm" onclick={() => oferecer(o)}>Criar oportunidade</button></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
  {/if}
</div>

<FormModal bind:aberto={abrirEntrega} titulo={`Marcar ${inteiro(n)} item(ns) como entregue`} largura="max-w-sm" form={formEntrega} rotulo="Marcar entregue" classe="">
  <Campo rotulo="Data da entrega"><input class="input" type="date" bind:value={entregaEm} /></Campo>
  <p class="mt-2 text-[11px] text-texto-3">O vencimento de cada um sai da validade do serviço no catálogo (laudo anual = 12 meses).</p>
</FormModal>

<FormModal bind:aberto={abrirNaoRenova} titulo={`${inteiro(n)} item(ns) não vão renovar`} largura="max-w-md" form={formNaoRenova} rotulo="Confirmar" tom="perigo" classe="">
  <Campo rotulo="Por quê (fica no item)"><input class="input" bind:value={motivo} placeholder="ex.: fechou a obra, trocou de fornecedor" /></Campo>
</FormModal>

<Confirmar bind:aberto={confirmarRenovar} titulo={`Abrir a renovação de ${inteiro(n)} item(ns)?`} texto="Cada item vira uma oportunidade no funil (origem renovação, mesmo serviço e o valor da última venda) e fica “em renovação”. Quando ela for ganha, o item fica renovado." rotulo="Abrir renovação" onconfirmar={renovar} />

{#if editando}
  <EditarItemCarteira item={editando} onfechar={() => (editando = null)} onmudou={carregar} />
{/if}
