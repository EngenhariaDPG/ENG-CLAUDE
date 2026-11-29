<script lang="ts">
  // Um serviço do catálogo (`id` vazio = novo, ou o modelo pronto escolhido na lista): os dados, o
  // checklist da execução, os documentos e a composição padrão de custo, com o custo e a margem
  // recalculados no servidor enquanto você edita (`servico_custo`, nada é gravado até Salvar).
  import { onMount, untrack } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { CustoHora, CustoServico, DadosServico, Servico } from '../gerado/api';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { moeda, pct } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import CampoValor from '$lib/ui/CampoValor.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import { pegarModelo, TIPOS_CUSTO, UNIDADES } from './servico';
  import BuscarSinapi from '../ui/BuscarSinapi.svelte';
  // [F10-R07] "Buscar no SINAPI" acrescenta a linha com o preço de referência da Caixa
  let sinapi = $state(false);

  let { id }: { id?: number } = $props();

  const VAZIO: DadosServico = {
    codigo: null, nome: '', descricao: null, categoria: null, unidade: 'servico', preco_base: null, exige_art: false,
    validade_meses: null, recorrente: false, periodicidade_meses: null, checklist: [], documentos: [], composicao: [],
  };
  let s = $state<Servico | null>(null);
  // a tela é recriada a cada caminho (`{#key}` no App), então o `id` não muda depois de aberta
  let d = $state<DadosServico | null>(untrack(() => id) ? null : (pegarModelo() ?? structuredClone(VAZIO)));
  let horas = $state<CustoHora[]>([]);
  let custo = $state<CustoServico | null>(null);
  let confirmarArquivo = $state(false);

  onMount(async () => {
    try {
      horas = await chamar('custo_hora_listar', { arquivados: true });
      if (id) {
        s = await chamar('servico_ver', { id });
        d = $state.snapshot(s.dados);
        custo = s.custo;
      }
    } catch (e) {
      tratarErro(e);
    }
  });

  // o custo acompanha a edição: pergunta ao servidor 400 ms depois da última mudança
  let espera: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const atual = d ? JSON.stringify(d) : null;
    if (!atual) return;
    clearTimeout(espera);
    espera = setTimeout(() => untrack(() => previa(JSON.parse(atual))), 400);
  });
  async function previa(dados: DadosServico) {
    try {
      custo = await chamar('servico_custo', { dados });
    } catch {
      /* linha ainda incompleta: o custo atualiza quando ficar válida */
    }
  }

  const form = new Formulario(async () => {
    if (!d) return;
    const salvo = await chamar('servico_salvar', { id: id ?? null, dados: d });
    toast.ok(id ? 'Serviço salvo' : 'Serviço criado no catálogo');
    if (!id) ir(`/catalogo/${salvo.id}`);
    else {
      s = salvo;
      d = $state.snapshot(salvo.dados);
    }
  });
  const erro = (campo: string) => form.de(campo, 'Confira este campo');
  const padrao = $derived(horas.find((h) => h.dados.padrao && !h.arquivado_em)?.id ?? null);

  function novaLinha() {
    d?.composicao.push({ tipo: 'hora', descricao: '', quantidade: '1', unidade: 'h', custo_unitario: null, custo_hora_id: padrao });
  }
  function mover<T>(lista: T[], i: number, passo: number) {
    const j = i + passo;
    if (j < 0 || j >= lista.length) return;
    [lista[i], lista[j]] = [lista[j], lista[i]];
  }
  async function arquivar() {
    if (!s) return;
    const r = await executar('servico_arquivar', { id: s.id, arquivar: !s.arquivado_em }, s.arquivado_em ? 'Serviço reativado' : 'Serviço arquivado');
    if (r) s = r;
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-3 flex items-center gap-3">
    <a class="link t-texto" href="#/catalogo">← Catálogo de serviços</a>
    {#if s?.arquivado_em}<span class="t-legenda text-alerta">arquivado</span>{/if}
  </div>
  <h1 class="mb-4 t-pagina font-semibold">{id ? (s?.dados.nome ?? 'Serviço') : 'Novo serviço'}</h1>
  {#if !d}
    <Carregando />
  {:else}
    <form class="grid gap-4 lg:grid-cols-[1fr_280px]" onsubmit={(e) => { e.preventDefault(); form.enviar(); }}>
      <div class="space-y-4">
        <section class="card">
          <div class="card-titulo">Serviço</div>
          <div class="grade-form p-4">
            <Campo rotulo="Nome" obrigatorio erro={erro('nome')} classe="inteiro"><input class="input" bind:value={d.nome} /></Campo>
            <Campo rotulo="Código" erro={erro('codigo')} dica="Curto, para achar rápido (PMOC-M)"><input class="input uppercase" maxlength="20" bind:value={d.codigo} /></Campo>
            <Campo rotulo="Categoria"><input class="input" bind:value={d.categoria} placeholder="Climatização, NR-13, Içamento…" /></Campo>
            <Campo rotulo="Cobrança">
              <select class="input" bind:value={d.unidade}>{#each Object.entries(UNIDADES) as [v, r] (v)}<option value={v}>{r}</option>{/each}</select>
            </Campo>
            <Campo rotulo="Preço base" erro={erro('preco_base')} dica="Preço de tabela, antes dos impostos"><CampoValor bind:valor={d.preco_base} /></Campo>
            <Campo rotulo="Validade do documento (meses)" erro={erro('validade_meses')} dica="Vazio = não vence">
              <input class="input w-28" type="number" min="1" max="120" value={d.validade_meses ?? ''} oninput={(e) => d && (d.validade_meses = e.currentTarget.value ? Number(e.currentTarget.value) : null)} />
            </Campo>
            <div class="flex flex-wrap items-center gap-4 pt-5 t-texto">
              <label class="flex items-center gap-2"><input type="checkbox" bind:checked={d.exige_art} /> Exige ART</label>
              <label class="flex items-center gap-2"><input type="checkbox" bind:checked={d.recorrente} /> Recorrente</label>
              {#if d.recorrente}
                <label class="flex items-center gap-2">a cada
                  <input class="input w-16" type="number" min="1" max="24" value={d.periodicidade_meses ?? 1} oninput={(e) => d && (d.periodicidade_meses = Number(e.currentTarget.value) || null)} /> mês(es)</label>
              {/if}
            </div>
            <Campo rotulo="Descrição do escopo" dica="Vai para a proposta (a partir da 0.3)" classe="inteiro"><textarea class="input" rows="3" bind:value={d.descricao}></textarea></Campo>
          </div>
        </section>

        <section class="card">
          <div class="card-titulo">Checklist da execução <button type="button" class="btn btn-sm ml-auto" onclick={() => d?.checklist.push({ texto: '', obrigatorio: true })}>+ Item</button></div>
          <div class="space-y-1.5 p-4">
            {#if !d.checklist.length}<p class="t-legenda text-texto-3">O que conferir ou fazer em toda execução. Vai para a ordem de serviço (0.5).</p>{/if}
            {#each d.checklist as item, i (i)}
              <div class="flex items-center gap-2">
                <span class="w-5 text-right font-mono t-legenda text-texto-3">{i + 1}</span>
                <input class="input flex-1" bind:value={item.texto} aria-label="Item do checklist" />
                <label class="flex items-center gap-1 t-legenda text-texto-2" title="Não dá para concluir a OS sem marcar"><input type="checkbox" bind:checked={item.obrigatorio} /> obrigatório</label>
                <button type="button" class="btn btn-fantasma btn-sm" title="Subir" onclick={() => d && mover(d.checklist, i, -1)}>↑</button>
                <button type="button" class="btn btn-fantasma btn-sm" title="Descer" onclick={() => d && mover(d.checklist, i, 1)}>↓</button>
                <button type="button" class="btn btn-fantasma btn-sm" title="Tirar" onclick={() => d?.checklist.splice(i, 1)}>×</button>
              </div>
            {/each}
          </div>
        </section>

        <section class="card">
          <div class="card-titulo">Documentos <button type="button" class="btn btn-sm ml-auto" onclick={() => d?.documentos.push({ nome: '', tipo: 'gera' })}>+ Documento</button></div>
          <div class="space-y-1.5 p-4">
            {#if !d.documentos.length}<p class="t-legenda text-texto-3">O que o serviço gera (laudo, relatório, ART) e o que ele exige do cliente (prontuário, planta).</p>{/if}
            {#each d.documentos as doc, i (i)}
              <div class="flex items-center gap-2">
                <select class="input w-32" bind:value={doc.tipo} aria-label="Gera ou exige"><option value="gera">Gera</option><option value="exige">Exige</option></select>
                <input class="input flex-1" bind:value={doc.nome} aria-label="Documento" />
                <button type="button" class="btn btn-fantasma btn-sm" title="Tirar" onclick={() => d?.documentos.splice(i, 1)}>×</button>
              </div>
            {/each}
          </div>
        </section>

        <section class="card">
          <div class="card-titulo">Composição padrão de custo
            <button type="button" class="btn btn-sm ml-auto" onclick={() => (sinapi = true)}>Buscar no SINAPI</button>
            <button type="button" class="btn btn-sm" onclick={novaLinha}>+ Linha</button></div>
          <div class="space-y-1.5 overflow-x-auto p-4">
            {#if !d.composicao.length}<p class="t-legenda text-texto-3">Horas, deslocamento, material, terceiros e a taxa da ART: é o ponto de partida do orçamento.</p>{/if}
            {#each d.composicao as l, i (i)}
              <div class="grid min-w-[820px] grid-cols-[125px_minmax(180px,1fr)_70px_55px_180px_105px_auto] items-center gap-2">
                <select class="input" bind:value={l.tipo} aria-label="Tipo" onchange={() => { if (l.tipo === 'hora' && !l.custo_hora_id) { l.custo_hora_id = padrao; l.unidade = 'h'; } }}>
                  {#each Object.entries(TIPOS_CUSTO) as [v, r] (v)}<option value={v}>{r}</option>{/each}
                </select>
                <input class="input" placeholder="Descrição" bind:value={l.descricao} aria-label="Descrição" />
                <input class="input num" inputmode="decimal" bind:value={l.quantidade} aria-label="Quantidade" />
                <input class="input" placeholder="un" bind:value={l.unidade} aria-label="Unidade" />
                {#if l.tipo === 'hora'}
                  <select class="input" aria-label="Custo da hora" value={l.custo_hora_id ?? ''} onchange={(e) => { l.custo_hora_id = e.currentTarget.value ? Number(e.currentTarget.value) : null; if (!l.custo_hora_id && l.custo_unitario === null) l.custo_unitario = '0'; }}>
                    <option value="">valor à mão →</option>
                    {#each horas as h (h.id)}<option value={h.id}>{h.dados.nome} ({moeda(h.valor_hora)}){h.arquivado_em ? ' — arquivado' : ''}</option>{/each}
                  </select>
                {:else}
                  <span class="text-right t-legenda text-texto-3">custo unitário</span>
                {/if}
                {#if l.tipo !== 'hora' || !l.custo_hora_id}
                  <CampoValor bind:valor={l.custo_unitario} />
                {:else}
                  <span class="num text-right t-legenda text-texto-2">{moeda(custo?.linhas[i]?.custo_unitario)}</span>
                {/if}
                <div class="flex items-center gap-1">
                  <span class="num w-24 text-right t-legenda">{moeda(custo?.linhas[i]?.total)}</span>
                  <button type="button" class="btn btn-fantasma btn-sm" title="Tirar" onclick={() => d?.composicao.splice(i, 1)}>×</button>
                </div>
              </div>
            {/each}
            {#if form.erro === 'composicao'}<p class="t-legenda text-perigo">Confira a composição.</p>{/if}
          </div>
        </section>
      </div>

      <aside class="space-y-3 lg:sticky lg:top-4 lg:self-start">
        <section class="card p-4 t-texto">
          <div class="rotulo">Custo pela composição</div>
          <div class="num t-pagina font-semibold">{moeda(custo?.total ?? '0')}</div>
          <div class="mt-1 t-legenda text-texto-2">{custo ? `${Number(custo.horas).toLocaleString('pt-BR')} h de trabalho` : ''}</div>
          <div class="mt-3 rotulo">Margem sobre o preço base</div>
          <div class="num t-pagina font-medium {custo?.margem_percentual && Number(custo.margem_percentual) < 0 ? 'text-perigo' : ''}">{custo?.margem_percentual ? pct(custo.margem_percentual) : '—'}</div>
          <div class="t-legenda text-texto-3">Antes dos impostos: eles entram no orçamento (0.3).</div>
          {#if custo?.avisos.length}
            <ul class="mt-3 space-y-1 t-legenda text-alerta">{#each custo.avisos as a (a)}<li>• {a}</li>{/each}</ul>
          {/if}
        </section>
        <div class="flex gap-2">
          {#if s}<button type="button" class="btn btn-fantasma" onclick={() => (s?.arquivado_em ? arquivar() : (confirmarArquivo = true))}>{s.arquivado_em ? 'Reativar' : 'Arquivar'}</button>{/if}
          <button class="btn btn-primario ml-auto" disabled={form.salvando}>{form.salvando ? 'Salvando…' : 'Salvar'}</button>
        </div>
        {#if !horas.length}<p class="t-legenda text-texto-2">Dica: cadastre o seu <a class="link" href="#/custo-hora">custo da hora</a> para as horas entrarem com o valor certo.</p>{/if}
      </aside>
    </form>
  {/if}
</div>
<Confirmar bind:aberto={confirmarArquivo} titulo="Arquivar o serviço?" texto="Ele sai do catálogo, mas nada é apagado: dá para ver nos arquivados e reativar." rotulo="Arquivar" onconfirmar={arquivar} />

<BuscarSinapi bind:aberto={sinapi} onescolher={(l) => d?.composicao.push(l)} />
