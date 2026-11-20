<script lang="ts">
  // Entradas (ADR 0031): o contato que chegou — formulário do site, WhatsApp, telefone, Instagram,
  // indicação. Responder em até 2 horas, virar oportunidade e os números de cada canal.
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { ir, rota } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import { ESTAGIOS, dataHora, inteiro, moeda, relativo, rotulo, telefone } from '$lib/formato';
  import type { CanalEntrada, Entrada, FiltroEntrada, PainelEntradas, ResultadoEntradas, SituacaoEntrada, Tarefa } from '$lib/tipos';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Kpi from '$lib/ui/Kpi.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import MensagemTarefa from '../../base/MensagemTarefa.svelte';
  import FormEntrada, { CANAIS_ENTRADA } from '../FormEntrada.svelte';
  import ConverterEntrada from '../ConverterEntrada.svelte';
  import CustosCanal from '../CustosCanal.svelte';

  const SITUACOES: Record<SituacaoEntrada, string> = { nova: 'Sem resposta', respondida: 'Respondida', oportunidade: 'Virou oportunidade', descartada: 'Descartada' };
  const TOM: Record<SituacaoEntrada, 'vermelho' | 'azul' | 'verde' | 'cinza'> = { nova: 'vermelho', respondida: 'azul', oportunidade: 'verde', descartada: 'cinza' };

  let painel = $state<PainelEntradas | null>(null);
  let lista = $state<Entrada[] | null>(null);
  // `?situacao=nova` vem do Hoje e do sininho (2.43, F4-R01): a lista já abre filtrada
  let situacao = $state<SituacaoEntrada | ''>((rota.consulta.get('situacao') as SituacaoEntrada | null) ?? '');
  let canal = $state<CanalEntrada | ''>('');
  let texto = $state('');
  let dias = $state(90);
  let sel = $state<number[]>([]);
  let timer: ReturnType<typeof setTimeout> | undefined;

  const filtro = $derived<FiltroEntrada>({ situacao: situacao || null, canal: canal || null, texto: texto || null, dias });
  const alvo = $derived<FiltroEntrada>(sel.length ? { ...filtro, ids: sel } : filtro);
  const n = $derived(sel.length || (lista?.length ?? 0));

  async function carregar() {
    try {
      [painel, lista] = await Promise.all([chamar('entrada_painel', { dias }), chamar('entrada_listar', { filtro })]);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => {
    carregar();
    if (rota.consulta.get('novo') === '1') novo = true;
  });
  const refiltrar = () => { sel = []; carregar(); };
  const buscar = () => { clearTimeout(timer); sel = []; timer = setTimeout(carregar, 250); };
  const marcar = (id: number) => (sel = sel.includes(id) ? sel.filter((x) => x !== id) : [...sel, id]);
  const todos = $derived(!!lista?.length && lista.every((e) => sel.includes(e.id)));

  function avisar(r: ResultadoEntradas, acao: string) {
    const fora = r.pulados.length ? ` · ${r.pulados.length} de fora` : '';
    if (r.feitos) toast.ok(`${acao}: ${inteiro(r.feitos)}${fora}`);
    else toast.erro(`${acao}: nenhum${fora}${r.pulados[0] ? ` (${r.pulados[0]})` : ''}`);
    sel = [];
    carregar();
  }
  async function respondidas() {
    const r = await executar('entrada_responder', { filtro: alvo });
    if (r) avisar(r, 'Marcados como respondidos');
  }
  let abrirDescarte = $state(false);
  let motivo = $state('');
  const formDescarte = new Formulario(async () => {
    const r = await chamar('entrada_descartar', { filtro: alvo, motivo: motivo || null });
    abrirDescarte = false;
    avisar(r, 'Descartados');
  });

  let novo = $state(false);
  let responder = $state(false);
  let tarefa = $state<Tarefa | null>(null);
  function abrirResposta(e: Entrada) {
    if (!e.tarefa_id) return;
    tarefa = { id: e.tarefa_id } as Tarefa;
    responder = true;
  }
  let converter = $state<Entrada | null>(null);
  let custos = $state(false);

  const tempo = (min: number | null) => (min === null ? '—' : min < 60 ? `${min} min` : min < 1440 ? `${Math.round(min / 6) / 10} h`.replace('.', ',') : `${Math.round(min / 1440)} d`);
  const canalRot = (c: string) => CANAIS_ENTRADA[c as CanalEntrada] ?? c;
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4 flex flex-wrap items-start justify-between gap-3">
    <div>
      <h1 class="titulo-pagina">Entradas</h1>
      <p class="sub">Quem procurou o escritório: formulário do site (lido do seu e-mail), WhatsApp, telefone, Instagram, indicação. Responda em até 2 horas — a agenda avisa com a mensagem pronta — e transforme em oportunidade com a origem certa.</p>
    </div>
    <div class="flex gap-2">
      <button class="btn" onclick={() => (custos = true)}>Custos de anúncio</button>
      <button class="btn btn-primario" onclick={() => (novo = true)}>Registrar contato</button>
    </div>
  </div>

  {#if painel}
    {@const tot = painel.canais.reduce((a, c) => ({ e: a.e + c.entradas, r: a.r + c.rapidas, o: a.o + c.oportunidades, g: a.g + c.ganhas, v: a.v + Number(c.valor_ganho), c: a.c + Number(c.custo) }), { e: 0, r: 0, o: 0, g: 0, v: 0, c: 0 })}
    <div class="mb-4 grid grid-cols-2 gap-3 md:grid-cols-5">
      <Kpi rotulo="Sem resposta" valor={inteiro(painel.sem_resposta)} detalhe={painel.atrasados ? `${inteiro(painel.atrasados)} há mais de 2 horas` : 'nenhum atrasado'} tom={painel.atrasados ? 'perigo' : painel.sem_resposta ? 'alerta' : 'ok'} onclick={() => { situacao = 'nova'; refiltrar(); }} />
      <Kpi rotulo={`Chegaram (${dias} dias)`} valor={inteiro(tot.e)} detalhe={tot.e ? `${Math.round((100 * tot.r) / tot.e)}% respondidos em até 2 h` : ''} />
      <Kpi rotulo="Viraram oportunidade" valor={inteiro(tot.o)} detalhe={tot.e ? `${Math.round((100 * tot.o) / tot.e)}% dos contatos` : ''} />
      <Kpi rotulo="Vendas" valor={inteiro(tot.g)} detalhe={moeda(tot.v)} tom={tot.g ? 'ok' : 'normal'} />
      <Kpi rotulo="Custo por venda" valor={tot.g && tot.c ? moeda(tot.c / tot.g) : '—'} detalhe={tot.c ? `anúncios: ${moeda(tot.c)}` : 'sem custo lançado'} />
    </div>
  {/if}

  <div class="card mb-4">
    <div class="flex flex-wrap items-center gap-2 border-b border-borda px-3 py-2">
      <input class="input max-w-xs" placeholder="Nome, telefone, e-mail, mensagem…" bind:value={texto} oninput={buscar} />
      <select class="input w-52" bind:value={situacao} onchange={refiltrar}>
        <option value="">Todas (sem descartadas)</option>
        {#each Object.entries(SITUACOES) as [k, v] (k)}<option value={k}>{v}</option>{/each}
      </select>
      <select class="input w-48" bind:value={canal} onchange={refiltrar}>
        <option value="">Todos os canais</option>
        {#each Object.entries(CANAIS_ENTRADA) as [k, v] (k)}<option value={k}>{v}</option>{/each}
      </select>
      <select class="input w-36" bind:value={dias} onchange={refiltrar}>
        <option value={7}>7 dias</option><option value={30}>30 dias</option><option value={90}>90 dias</option><option value={365}>12 meses</option>
      </select>
      <span class="ml-auto text-[12px] text-texto-3">{inteiro(lista?.length ?? 0)} contato(s)</span>
    </div>
    <div class="flex flex-wrap items-center gap-1.5 border-b border-borda bg-superficie-2 px-3 py-2 text-[12px]">
      <span class="mr-1">Para <b>{sel.length ? `${inteiro(sel.length)} selecionado(s)` : `todos os ${inteiro(lista?.length ?? 0)} da lista`}</b>:</span>
      <button class="btn btn-sm" disabled={!n} onclick={respondidas}>Marcar respondidos</button>
      <button class="btn btn-sm" disabled={!n} onclick={() => { motivo = ''; abrirDescarte = true; }}>Descartar…</button>
      {#if sel.length}<button class="link ml-auto" onclick={() => (sel = [])}>Limpar seleção</button>{/if}
    </div>
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      <Vazio titulo="Nenhum contato aqui" texto="Registre quem ligou ou mandou WhatsApp em “Registrar contato”. Os e-mails do formulário do site entram sozinhos (Configurações → E-mail → Formulário do site)." />
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr>
            <th class="w-8"><input type="checkbox" checked={todos} onchange={() => (sel = todos ? [] : (lista ?? []).map((e) => e.id))} /></th>
            <th>Chegou</th><th>Quem</th><th>O que pediu</th><th>Situação</th><th class="num">Resposta</th><th></th>
          </tr></thead>
          <tbody>
            {#each lista as e (e.id)}
              <tr class={sel.includes(e.id) ? 'bg-acento-suave' : ''}>
                <td><input type="checkbox" checked={sel.includes(e.id)} onchange={() => marcar(e.id)} /></td>
                <td class="text-[12px]"><div>{dataHora(e.recebido_em)}</div><div class="text-texto-3">{canalRot(e.canal)}{e.anuncio ? ` · ${e.anuncio}` : ''}</div></td>
                <td>
                  <div class="font-medium">{e.nome ?? e.empresa_nome ?? '—'}</div>
                  <div class="text-[11px] text-texto-3">{[e.nome ? e.empresa_nome : null, e.telefone ? telefone(e.telefone) : null, e.email, e.cidade].filter(Boolean).join(' · ')}</div>
                </td>
                <td><div class="line-clamp-2 max-w-sm text-[12px]" title={e.mensagem ?? ''}>{e.servico_nome ? `${e.servico_nome}: ` : ''}{e.mensagem ?? ''}</div></td>
                <td>
                  <Badge texto={SITUACOES[e.situacao] ?? e.situacao} tom={TOM[e.situacao] ?? 'cinza'} />
                  {#if e.situacao === 'nova'}<div class="text-[11px] text-texto-3">{relativo(e.recebido_em)}</div>{/if}
                  {#if e.oportunidade_id}<div class="text-[11px]"><a class="link" href="#/oportunidades/{e.oportunidade_id}">{e.oportunidade_codigo}</a> · {rotulo(ESTAGIOS, e.oportunidade_estagio)}</div>{/if}
                  {#if e.motivo}<div class="max-w-[10rem] truncate text-[11px] text-texto-3">{e.motivo}</div>{/if}
                </td>
                <td class="num text-[12px] {e.minutos_resposta !== null && e.minutos_resposta > 120 ? 'text-alerta' : ''}">{tempo(e.minutos_resposta)}</td>
                <td><div class="flex flex-col items-end gap-1">
                  {#if e.situacao === 'nova' && e.tarefa_id}<button class="btn btn-sm btn-primario" onclick={() => abrirResposta(e)}>Responder</button>{/if}
                  {#if e.situacao === 'nova' || e.situacao === 'respondida'}<button class="btn btn-sm" onclick={() => (converter = e)}>Virar oportunidade</button>{/if}
                  {#if e.situacao === 'descartada'}<button class="btn btn-sm" onclick={() => executar('entrada_reabrir', { id: e.id }, 'Contato reaberto').then(carregar)}>Reabrir</button>{/if}
                  {#if e.oportunidade_id}<button class="btn btn-sm btn-fantasma" onclick={() => ir(`/oportunidades/${e.oportunidade_id}`)}>Abrir</button>{/if}
                </div></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </div>

  {#if painel?.canais.length}
    <section class="card">
      <div class="card-titulo">Por canal <span class="font-normal text-texto-3">últimos {dias} dias · o custo vem de "Custos de anúncio"</span></div>
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Canal</th><th class="num">Chegaram</th><th class="num">Em até 2 h</th><th class="num">Tempo médio</th><th class="num">Oportunidades</th><th class="num">Vendas</th><th class="num">Vendido</th><th class="num">Custo</th><th class="num">Custo por venda</th></tr></thead>
          <tbody>
            {#each painel.canais as c (c.canal)}
              <tr>
                <td>{canalRot(c.canal)}</td>
                <td class="num">{inteiro(c.entradas)}</td>
                <td class="num">{c.entradas ? `${Math.round((100 * c.rapidas) / c.entradas)}%` : '—'}</td>
                <td class="num">{tempo(c.minutos_medio === null ? null : Math.round(c.minutos_medio))}</td>
                <td class="num">{inteiro(c.oportunidades)}</td>
                <td class="num">{inteiro(c.ganhas)}</td>
                <td class="num">{moeda(c.valor_ganho)}</td>
                <td class="num">{Number(c.custo) ? moeda(c.custo) : '—'}</td>
                <td class="num">{c.ganhas && Number(c.custo) ? moeda(Number(c.custo) / c.ganhas) : '—'}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    </section>
  {/if}
</div>

<FormEntrada bind:aberto={novo} onsalvo={carregar} />
<MensagemTarefa bind:aberto={responder} {tarefa} onmudou={carregar} />
{#if converter}<ConverterEntrada entrada={converter} onfechar={() => (converter = null)} />{/if}
{#if custos && painel}<CustosCanal bind:aberto={custos} lista={painel.custos} onmudou={carregar} />{/if}

<FormModal bind:aberto={abrirDescarte} titulo={`Descartar ${inteiro(n)} contato(s)`} largura="max-w-md" form={formDescarte} rotulo="Descartar" tom="perigo" classe="">
  <Campo rotulo="Por quê"><input class="input" bind:value={motivo} placeholder="ex.: spam, engano, fora da região" /></Campo>
</FormModal>
