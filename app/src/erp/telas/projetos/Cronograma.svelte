<script lang="ts">
  // O cronograma do projeto (1.2), no jeito do MS Project: a tabela das etapas à esquerda (nome com
  // recuo para os grupos, duração, começo e fim calculados, predecessoras "2;3II+1", % feito) e o
  // Gantt à direita, linha a linha. Embaixo, o detalhe da etapa escolhida (não começar antes de,
  // datas reais, responsável). As datas são calculadas no servidor enquanto edita (`projeto_calcular`,
  // sem gravar); "Salvar" grava; "Guardar linha de base" guarda o planejado para comparar depois.
  import { untrack } from 'svelte';
  import { chamar, executar } from '../../api';
  import type { Calculo, Etapa, ProjetoCompleto } from '../../gerado/api';
  import { paraErro } from '$lib/canal';
  import { data as dataBr, hojeISO } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import Gantt from './Gantt.svelte';
  import { grupos, lerDependencias, mover, mudarNivel, novaEtapa, textoDependencias, tirar } from './cronograma';

  let { projeto, onmudou }: { projeto: ProjetoCompleto; onmudou: (p: ProjetoCompleto) => void } = $props();

  // a cópia que a tela edita e as datas dela (o efeito abaixo enche ao abrir e a cada gravação)
  let etapas = $state<Etapa[]>([]);
  let calc = $state<Calculo | null>(null);
  let sel = $state(-1);
  let zoom = $state<'dia' | 'semana' | 'mes'>('dia');
  let base = $state(true);
  let erro = $state('');
  let ocupado = $state(false);
  let confirmarBase = $state(false);
  // o texto das predecessoras de cada linha enquanto a pessoa digita (lido ao sair do campo)
  let deps = $state<Record<number, string>>({});

  const LINHA = 32;
  const CABECALHO = 44;
  const sujo = $derived(JSON.stringify(etapas) !== JSON.stringify(projeto.cronograma));
  const grupo = $derived(grupos(etapas));
  const fechado = $derived(projeto.resumo.arquivado || projeto.resumo.status === 'cancelado');
  const temBase = $derived(etapas.some((e) => e.base_fim));

  // quando o projeto muda de fora (gravou), recomeça dele
  $effect(() => {
    const p = projeto;
    untrack(() => {
      etapas = structuredClone($state.snapshot(p.cronograma));
      calc = p.calculo;
      deps = {};
    });
  });

  // as datas acompanham a edição: pergunta ao servidor 400 ms depois da última mudança
  let espera: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const atual = JSON.stringify(etapas);
    if (!sujo) return;
    clearTimeout(espera);
    espera = setTimeout(() => untrack(async () => {
      try {
        calc = await chamar('projeto_calcular', { id: projeto.resumo.id, etapas: JSON.parse(atual) });
        erro = '';
      } catch (e) {
        erro = paraErro(e).message;
      }
    }), 400);
  });

  function adicionar(marco: boolean) {
    const i = sel >= 0 ? sel + 1 : etapas.length;
    const nivel = sel >= 0 ? etapas[sel].nivel + (grupo[sel] ? 1 : 0) : 0;
    const e = novaEtapa(etapas, marco ? 'Marco' : 'Etapa nova', marco, nivel);
    // por padrão, a nova depende da de cima (se ela não for grupo)
    if (i > 0 && !grupo[i - 1] && etapas[i - 1]) e.depende_de = [{ etapa: etapas[i - 1].id, tipo: 'ti', folga: 0 }];
    etapas = [...etapas.slice(0, i), e, ...etapas.slice(i)];
    sel = i;
  }
  function lerDeps(i: number) {
    const t = deps[i];
    if (t === undefined) return;
    const r = lerDependencias(t, etapas, etapas[i].id);
    if (typeof r === 'string') erro = r;
    else {
      etapas[i].depende_de = r;
      erro = '';
    }
    delete deps[i];
  }
  async function salvar() {
    ocupado = true;
    try {
      onmudou(await chamar('projeto_cronograma', { id: projeto.resumo.id, etapas }));
      erro = '';
    } catch (e) {
      erro = paraErro(e).message;
    } finally {
      ocupado = false;
    }
  }
  async function guardarBase() {
    const r = await executar('projeto_linha_base', { id: projeto.resumo.id }, 'Linha de base guardada');
    if (r) onmudou(r);
  }
  function concluirHoje(i: number) {
    etapas[i].concluida_em = hojeISO();
    etapas[i].iniciada_em ??= calc?.etapas[i]?.inicio ?? hojeISO();
    etapas[i].percentual = 100;
  }
</script>

<section class="card">
  <div class="card-titulo flex-wrap">
    <span>Cronograma</span>
    {#if calc && etapas.length}
      <span class="text-[12px] font-normal text-texto-2">
        {calc.inicio ? dataBr(calc.inicio) : ''} a {calc.fim ? dataBr(calc.fim) : ''} · {calc.percentual}% feito
        {#if calc.atrasadas} · <span class="text-perigo">{calc.atrasadas} atrasada(s)</span>{/if}
        {#if calc.desvio} · <span class={calc.desvio > 0 ? 'text-perigo' : 'text-ok'}>{calc.desvio > 0 ? `${calc.desvio} dia(s) além da linha de base` : `${-calc.desvio} dia(s) adiantado`}</span>{/if}
      </span>
    {/if}
    <div class="ml-auto flex flex-wrap items-center gap-1.5 font-normal">
      <select class="input h-7 w-28 text-[12px]" bind:value={zoom} aria-label="Escala">
        <option value="dia">Dias</option><option value="semana">Semanas</option><option value="mes">Meses</option>
      </select>
      <label class="flex items-center gap-1 text-[12px]"><input type="checkbox" bind:checked={base} /> Linha de base</label>
      <button class="btn btn-sm" onclick={() => window.print()}>Imprimir</button>
    </div>
  </div>
  {#if !fechado}
    <div class="flex flex-wrap items-center gap-1.5 border-b border-borda px-4 py-2">
      <button class="btn btn-sm" onclick={() => adicionar(false)}>+ Etapa</button>
      <button class="btn btn-sm" onclick={() => adicionar(true)}>+ Marco</button>
      <span class="mx-1 h-5 w-px bg-borda"></span>
      <button class="btn btn-sm" disabled={sel < 0} title="Avançar (sair do grupo)" onclick={() => (etapas = mudarNivel(etapas, sel, -1))}>⇤</button>
      <button class="btn btn-sm" disabled={sel < 1} title="Recuar (entrar no grupo de cima)" onclick={() => (etapas = mudarNivel(etapas, sel, 1))}>⇥</button>
      <button class="btn btn-sm" disabled={sel < 1} title="Subir" onclick={() => { const l = mover(etapas, sel, -1); if (l !== etapas) { etapas = l; sel--; } }}>↑</button>
      <button class="btn btn-sm" disabled={sel < 0 || sel >= etapas.length - 1} title="Descer" onclick={() => { const l = mover(etapas, sel, 1); if (l !== etapas) { etapas = l; sel++; } }}>↓</button>
      <button class="btn btn-sm btn-fantasma" disabled={sel < 0} onclick={() => { etapas = tirar(etapas, sel); sel = Math.min(sel, etapas.length - 1); }}>Tirar</button>
      <div class="ml-auto flex items-center gap-1.5">
        {#if sujo}
          <span class="text-[12px] text-alerta">não salvo</span>
          <button class="btn btn-sm btn-fantasma" onclick={() => { etapas = structuredClone($state.snapshot(projeto.cronograma)); calc = projeto.calculo; erro = ''; }}>Desfazer</button>
        {/if}
        <button class="btn btn-sm btn-primario" disabled={!sujo || ocupado || !!erro} onclick={salvar}>Salvar o cronograma</button>
        <button class="btn btn-sm" disabled={sujo || !etapas.length} onclick={() => (temBase ? (confirmarBase = true) : guardarBase())}>Guardar linha de base</button>
      </div>
    </div>
  {/if}
  {#if erro}<p class="border-b border-borda bg-perigo-suave px-4 py-2 text-[12px] text-perigo">{erro}</p>{/if}

  {#if !etapas.length}
    <p class="px-4 py-6 text-center text-[13px] text-texto-3">Sem etapas ainda. "+ Etapa" cria a primeira; cada nova depende da de cima (mude em Predecessoras). Recue (⇥) para montar grupos, como "Campo" e "Escritório".</p>
  {:else}
    <div class="flex max-h-[70vh] overflow-auto">
      <!-- a tabela (fica parada quando o Gantt rola para o lado) -->
      <table class="sticky left-0 z-10 shrink-0 border-r border-borda bg-superficie text-[12px]" style="border-collapse: collapse">
        <thead>
          <tr style="height: {CABECALHO}px" class="text-left text-texto-2">
            <th class="w-8 px-1 text-center">#</th><th class="w-64 px-1">Etapa</th><th class="w-14 px-1">Dias</th>
            <th class="w-20 px-1">Começo</th><th class="w-20 px-1">Fim</th><th class="w-20 px-1">Predec.</th><th class="w-12 px-1">%</th>
          </tr>
        </thead>
        <tbody>
          {#each etapas as e, i (e.id)}
            {@const c = calc?.etapas[i]}
            <tr style="height: {LINHA}px" class="border-t border-borda/50 {i === sel ? 'bg-acento-suave' : ''}" onclick={() => (sel = i)}>
              <td class="px-1 text-center text-texto-3">{i + 1}</td>
              <td class="px-1">
                <div class="flex items-center" style="padding-left: {e.nivel * 14}px">
                  {#if c?.critica && !grupo[i]}<span class="mr-1 h-1.5 w-1.5 shrink-0 rounded-full bg-perigo" title="No caminho crítico"></span>{/if}
                  <input class="w-full bg-transparent px-1 py-0.5 outline-none focus:bg-superficie {grupo[i] ? 'font-semibold' : ''} {c?.atrasada && !grupo[i] ? 'text-perigo' : ''}"
                    disabled={fechado} bind:value={e.nome} onfocus={() => (sel = i)} aria-label="Nome da etapa {i + 1}" />
                </div>
              </td>
              <td class="px-1"><input class="num w-full bg-transparent px-1 outline-none focus:bg-superficie" type="number" min="0" disabled={fechado || grupo[i]}
                value={grupo[i] ? '' : e.duracao} oninput={(ev) => (e.duracao = Math.max(0, Number(ev.currentTarget.value) || 0))} onfocus={() => (sel = i)} aria-label="Duração da etapa {i + 1}" /></td>
              <td class="px-1 whitespace-nowrap text-texto-2">{c ? dataBr(c.inicio).slice(0, 5) : ''}</td>
              <td class="px-1 whitespace-nowrap {c?.atrasada ? 'text-perigo' : 'text-texto-2'}">{c ? dataBr(c.fim).slice(0, 5) : ''}</td>
              <td class="px-1"><input class="w-full bg-transparent px-1 outline-none focus:bg-superficie" disabled={fechado || grupo[i]}
                value={deps[i] ?? textoDependencias(e.depende_de, etapas)} oninput={(ev) => (deps[i] = ev.currentTarget.value)} onblur={() => lerDeps(i)}
                onfocus={() => (sel = i)} aria-label="Predecessoras da etapa {i + 1}" /></td>
              <td class="px-1">{#if grupo[i]}<span class="num text-texto-2">{c?.percentual ?? 0}</span>{:else}<input class="num w-full bg-transparent px-1 outline-none focus:bg-superficie" type="number" min="0" max="100"
                disabled={fechado} value={e.percentual} oninput={(ev) => (e.percentual = Math.min(100, Math.max(0, Number(ev.currentTarget.value) || 0)))} onfocus={() => (sel = i)} aria-label="% feito da etapa {i + 1}" />{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      <Gantt {etapas} calculo={calc} {zoom} mostrarBase={base} uteis={projeto.resumo.dados.calendario === 'uteis'}
        entrega={projeto.resumo.dados.entrega_prevista} bind:selecionada={sel} linha={LINHA} cabecalho={CABECALHO} />
    </div>
  {/if}

  {#if sel >= 0 && etapas[sel] && !grupo[sel]}
    {@const e = etapas[sel]}
    <div class="grid gap-3 border-t border-borda px-4 py-3 sm:grid-cols-3 lg:grid-cols-6">
      <Campo rotulo="Não começar antes de"><input class="input" type="date" disabled={fechado} bind:value={e.inicio_fixo} /></Campo>
      <Campo rotulo="Começou em"><input class="input" type="date" disabled={fechado} bind:value={e.iniciada_em} /></Campo>
      <Campo rotulo="Terminou em"><input class="input" type="date" disabled={fechado} value={e.concluida_em ?? ''}
        onchange={(ev) => { e.concluida_em = ev.currentTarget.value || null; if (e.concluida_em) e.percentual = 100; }} /></Campo>
      <Campo rotulo="Responsável"><input class="input" disabled={fechado} bind:value={e.responsavel} /></Campo>
      <Campo rotulo="Observação" classe="lg:col-span-2"><input class="input" disabled={fechado} bind:value={e.observacao} /></Campo>
      <div class="flex flex-wrap items-center gap-2 text-[12px] text-texto-2 sm:col-span-3 lg:col-span-6">
        {#if calc?.etapas[sel]}
          {@const c = calc.etapas[sel]}
          <span>Folga: {c.folga} dia(s){c.critica ? ' · no caminho crítico' : ''}</span>
          {#if e.base_fim}<span>· Linha de base: {dataBr(e.base_inicio ?? '')} a {dataBr(e.base_fim)}{c.desvio ? ` (${c.desvio > 0 ? '+' : ''}${c.desvio} dia(s))` : ''}</span>{/if}
        {/if}
        {#if !e.concluida_em && !fechado}<button class="btn btn-sm ml-auto" onclick={() => concluirHoje(sel)}>Terminou hoje</button>{/if}
      </div>
    </div>
  {/if}
  <p class="border-t border-borda px-4 py-2 text-[11px] text-texto-3">
    Predecessoras pelo número da linha: <b>2</b> (começa quando a 2 termina), <b>2II</b> (começa junto com a 2), <b>2TT</b> (termina junto),
    <b>2+3</b> (3 dias depois). {projeto.resumo.dados.calendario === 'uteis' ? 'Durações em dias úteis (segunda a sexta).' : 'Durações em dias corridos.'}
    Vermelho: caminho crítico (atrasar atrasa o projeto). Losango: marco.
  </p>
</section>

<Confirmar bind:aberto={confirmarBase} titulo="Trocar a linha de base?" texto="A linha de base de agora será substituída pelas datas atuais do cronograma." rotulo="Trocar" onconfirmar={guardarBase} />
