<script lang="ts">
  // O catálogo de serviços do CRM. Desde a 2.44 (F5-R01 e F5-R02, docs/acabamento/fase-5.md), com o
  // Eng ERP ligado e o catálogo dele já recebido, o ERP é o dono: aqui só se lê (sem "Novo serviço" e
  // sem editar), com "Editar no Eng ERP" e a conferência que junta os serviços de mesmo nome. Com a
  // integração desligada, tudo como antes (F5-R08).
  import { onMount } from 'svelte';
  import type { ConferenciaCatalogo } from '$lib/gerado/api';
  import ConferenciaCatalogoTela from '../ConferenciaCatalogo.svelte';
  import { abrirNoErp } from '../erp';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { rota } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import type { Motivo, Pacote, Servico } from '$lib/tipos';
  import { moeda, paraDecimal, decimalParaInput } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import CampoValor from '$lib/ui/CampoValor.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  let lista = $state<Servico[] | null>(null);
  let aberto = $state(false);
  let sel = $state<Servico | null>(null);
  type PacoteEd = { nome: string; escopo: string; prazo_dias: string | number; preco: string };
  let motivos = $state<Motivo[]>([]);
  let temas = $state<{ codigo: string; rotulo: string; norma: string }[]>([]);
  // checklist, documentos, ART e validade eram do Técnico (ADR 0025): não aparecem, mas vão de volta como estão
  let d = $state({ nome: '', unidade: 'serviço', preco_base: null as string | null, exige_art: false, recorrente: false, checklist: '', docs: '', descricao_padrao: '',
    validade_meses: '' as string | number, pacotes: [] as PacoteEd[], relacionados: [] as number[], motivos: [] as number[], temas: [] as string[] });

  let conf = $state<ConferenciaCatalogo | null>(null);
  /** O ERP é o dono do catálogo (só leitura aqui). */
  const doErp = $derived(conf?.erp_e_dono ?? false);
  /** Com o ERP dono, a lista mostra os serviços dele (a cópia); sem ele, os do CRM. */
  const visiveis = $derived((lista ?? []).filter((s) => (doErp ? s.id_erp != null : true)));

  async function carregar() {
    try {
      [lista, conf] = await Promise.all([chamar('servico_listar'), chamar('catalogo_conferencia', {})]);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => {
    carregar();
    if (rota.consulta.get('novo') === '1') abrir(null);
  });
  $effect(() => aoNovo(() => abrir(null)));

  function abrir(s: Servico | null) {
    if (doErp) return; // o ERP é o dono: editar é lá
    sel = s;
    chamar('motivo_listar').then((m) => (motivos = m)).catch(() => {});
    chamar('raio_x_temas').then((t) => (temas = t)).catch(() => {});
    const pac = (p: Pacote): PacoteEd => ({ nome: p.nome, escopo: p.escopo ?? '', prazo_dias: p.prazo_dias ?? '', preco: decimalParaInput(p.preco) });
    d = s
      ? { nome: s.nome, unidade: s.unidade, preco_base: s.preco_base, exige_art: s.exige_art, recorrente: s.recorrente,
          checklist: s.checklist_padrao.join('\n'), docs: s.docs_obrigatorios.join('\n'), descricao_padrao: s.descricao_padrao ?? '',
          validade_meses: s.validade_meses ?? '', pacotes: s.pacotes.map(pac), relacionados: [...s.relacionados], motivos: [...s.motivos], temas: [...s.temas] }
      : { nome: '', unidade: 'serviço', preco_base: null, exige_art: false, recorrente: false, checklist: '', docs: '', descricao_padrao: '',
          validade_meses: '', pacotes: [], relacionados: [], motivos: [], temas: [] };
    aberto = true;
  }
  const alternar = (l: number[], v: number) => (l.includes(v) ? l.filter((x) => x !== v) : [...l, v]);

  const form = new Formulario(async () => {
    await chamar('servico_salvar', {
      id: sel?.id ?? null,
      dados: {
        nome: d.nome, unidade: d.unidade, preco_base: d.preco_base, exige_art: d.exige_art, recorrente: d.recorrente,
        checklist_padrao: d.checklist.split('\n'), docs_obrigatorios: d.docs.split('\n'), descricao_padrao: d.descricao_padrao,
        validade_meses: d.validade_meses === '' ? null : Number(d.validade_meses),
        pacotes: d.pacotes.filter((p) => p.nome.trim()).map((p) => ({ nome: p.nome, escopo: p.escopo || null, prazo_dias: p.prazo_dias === '' ? null : Number(p.prazo_dias), preco: paraDecimal(p.preco) ?? '0' })),
        relacionados: d.relacionados,
        motivos: d.motivos,
        temas: d.temas,
      },
    });
    toast.ok('Serviço salvo');
    aberto = false;
    carregar();
  });
  async function arquivar() {
    if (sel && (await executar('servico_arquivar', { id: sel.id }, 'Serviço arquivado'))) {
      aberto = false;
      carregar();
    }
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4 flex items-center justify-between">
    <div>
      <h1 class="titulo-pagina">Catálogo de serviços</h1>
      {#if doErp}
        <p class="sub" data-so-leitura>O catálogo e o preço vêm do Eng ERP: aqui é só para ler. Para mudar um serviço, edite no Eng ERP; a mudança chega na próxima conversa.</p>
      {:else}
        <p class="sub">Preço base, pacotes e a descrição que vai para a proposta. O que cada atividade obriga a ter fica na <a class="link" href="#/config/obrigacoes">tabela de obrigações</a>.</p>
      {/if}
    </div>
    {#if doErp}
      <button class="btn btn-primario" onclick={() => abrirNoErp('/catalogo')}>Editar no Eng ERP</button>
    {:else}
      <button class="btn btn-primario" onclick={() => abrir(null)}>Novo serviço</button>
    {/if}
  </div>
  {#if doErp && conf}<ConferenciaCatalogoTela bind:conf={conf} />{/if}
  {#if !lista}
    <Carregando />
  {:else}
    <div class="grid gap-3 md:grid-cols-2">
      {#each visiveis as s (s.id)}
        <button class="card p-4 text-left {doErp ? 'cursor-default' : 'hover:border-acento/40'}" onclick={() => abrir(s)} data-servico>
          <div class="flex items-start justify-between gap-2">
            <div class="text-[14px] font-semibold">{#if s.codigo_erp}<span class="mr-1 font-mono text-[11px] font-normal text-texto-3">{s.codigo_erp}</span>{/if}{s.nome}</div>
            <div class="text-right text-[13px] tabular-nums">{Number(s.preco_base) > 0 ? moeda(s.preco_base) : 'sob orçamento'}<div class="text-[11px] text-texto-3">por {s.unidade}</div></div>
          </div>
          <div class="mt-1.5 flex gap-1.5">
            {#if s.recorrente}<Badge texto="recorrente" tom="azul" />{/if}
            {#if s.pacotes.length}<Badge texto="{s.pacotes.length} pacote(s)" tom="verde" />{/if}
          </div>
          {#if s.descricao_padrao}<p class="mt-2 line-clamp-2 text-[12px] text-texto-2">{s.descricao_padrao}</p>{/if}
        </button>
      {/each}
    </div>
  {/if}
</div>

<FormModal bind:aberto titulo={sel ? 'Editar serviço' : 'Novo serviço'} largura="max-w-2xl" {form} classe="">
  <div class="grade-form">
    <Campo rotulo="Nome" obrigatorio classe="inteiro"><input class="input" bind:value={d.nome} /></Campo>
    <Campo rotulo="Unidade de preço"><input class="input" list="unidades" bind:value={d.unidade} />
      <datalist id="unidades"><option>serviço</option><option>mês</option><option>hora</option><option>equipamento</option><option>visita</option><option>m²</option></datalist>
    </Campo>
    <Campo rotulo="Preço base" dica="0 = sob orçamento"><CampoValor bind:valor={d.preco_base} /></Campo>
    <label class="flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={d.recorrente} /> Serviço recorrente (PMOC, RT, reinspeção)</label>
    <div class="inteiro">
      <span class="rotulo">Pacotes prontos <span class="font-normal text-texto-3">(escopo, prazo e preço fechados: proposta em 2 minutos)</span></span>
      {#each d.pacotes as p, i (i)}
        <div class="mb-1.5 grid grid-cols-[1fr_2fr_80px_110px_auto] gap-1.5">
          <input class="input" bind:value={p.nome} placeholder="Básico" />
          <input class="input" bind:value={p.escopo} placeholder="O que inclui" />
          <input class="input" type="number" min="0" bind:value={p.prazo_dias} placeholder="dias" />
          <input class="input" bind:value={p.preco} inputmode="decimal" placeholder="R$" />
          <button type="button" class="btn btn-fantasma btn-sm" aria-label="Remover pacote" onclick={() => (d.pacotes = d.pacotes.filter((_, j) => j !== i))}>✕</button>
        </div>
      {/each}
      <button type="button" class="btn btn-sm" onclick={() => (d.pacotes = [...d.pacotes, { nome: '', escopo: '', prazo_dias: '', preco: '' }])}>Adicionar pacote</button>
    </div>
    <div class="inteiro">
      <span class="rotulo">Quem compra este, costuma precisar também de</span>
      <p class="mb-1 text-[11px] text-texto-3">O Raio-X de oportunidades sugere oferecer, a quem comprou este serviço, os marcados que ele ainda não comprou. As opções são os serviços deste catálogo.</p>
      <div class="flex flex-wrap gap-x-4 gap-y-1">
        {#each (lista ?? []).filter((x) => x.id !== sel?.id) as o (o.id)}
          <label class="flex items-center gap-1.5 text-[12px]"><input type="checkbox" checked={d.relacionados.includes(o.id)} onchange={() => (d.relacionados = alternar(d.relacionados, o.id))} />{o.nome}</label>
        {/each}
      </div>
    </div>
    <div class="inteiro">
      <span class="rotulo">Motivos de compra <a class="link font-normal" href="#/vendas?aba=motivos">gerenciar</a></span>
      <div class="max-h-36 space-y-0.5 overflow-y-auto">
        {#each motivos as m (m.id)}
          <label class="flex items-start gap-1.5 text-[12px]"><input type="checkbox" class="mt-0.5" checked={d.motivos.includes(m.id)} onchange={() => (d.motivos = alternar(d.motivos, m.id))} /><span><b>{m.forca}</b> · {m.descricao}</span></label>
        {/each}
      </div>
    </div>
    <div class="inteiro">
      <span class="rotulo">Necessidades que este serviço atende <span class="font-normal text-texto-3">(o Raio-X indica o serviço quando acha evidência delas)</span></span>
      <div class="flex flex-wrap gap-1.5">
        {#each temas as t (t.codigo)}
          <label class="flex items-center gap-1.5 rounded-[2px] border border-borda px-2 py-1 text-[12px] {d.temas.includes(t.codigo) ? 'border-acento bg-acento-suave' : ''}">
            <input type="checkbox" checked={d.temas.includes(t.codigo)} onchange={() => (d.temas = d.temas.includes(t.codigo) ? d.temas.filter((x) => x !== t.codigo) : [...d.temas, t.codigo])} />
            {t.rotulo}{#if t.norma}<span class="text-texto-3">· {t.norma}</span>{/if}
          </label>
        {/each}
      </div>
    </div>
    <Campo rotulo="Descrição padrão na proposta" classe="inteiro"><textarea class="input" rows="3" bind:value={d.descricao_padrao}></textarea></Campo>
  </div>
  {#snippet acoes()}
    {#if sel}<button class="btn btn-perigo mr-auto" onclick={arquivar}>Arquivar</button>{/if}
  {/snippet}
</FormModal>
