<script lang="ts">
  // Entradas (ADR 0031): o contato que chegou — formulário do site, WhatsApp, telefone, Instagram,
  // indicação. Responder em até 2 horas, virar oportunidade e os números de cada canal. No molde de
  // lista desde a 2.45 [F6-R02]: as situações viraram abas com a contagem.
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
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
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
  // as ativas (sem as descartadas) e as descartadas: as abas filtram aqui, para mostrar a contagem [F6-R02]
  let ativas = $state<Entrada[] | null>(null);
  let descartadas = $state<Entrada[]>([]);
  // `?situacao=nova` vem do Hoje e do sininho (2.43, F4-R01): a lista já abre filtrada
  let situacao = $state<SituacaoEntrada | ''>((rota.consulta.get('situacao') as SituacaoEntrada | null) ?? '');
  let canal = $state<CanalEntrada | ''>('');
  let texto = $state('');
  let dias = $state(90);
  let sel = $state<number[]>([]);

  const filtro = $derived<FiltroEntrada>({ situacao: situacao || null, canal: canal || null, texto: texto || null, dias });
  /** A lista da aba: "Todas" são as ativas; as ações em lote usam o mesmo filtro no servidor (`filtro`). */
  const lista = $derived(!ativas ? null : situacao === 'descartada' ? descartadas : ativas.filter((e) => !situacao || e.situacao === situacao));
  const abas = $derived([
    { id: '', rotulo: 'Todas', contagem: ativas?.length ?? 0 },
    ...(Object.entries(SITUACOES) as [SituacaoEntrada, string][]).map(([id, rotulo]) => ({
      id, rotulo, contagem: id === 'descartada' ? descartadas.length : (ativas ?? []).filter((e) => e.situacao === id).length,
    })),
  ]);
  const alvo = $derived<FiltroEntrada>(sel.length ? { ...filtro, ids: sel } : filtro);
  const n = $derived(sel.length || (lista?.length ?? 0));

  async function carregar() {
    try {
      const base = { ...filtro, situacao: null };
      [painel, ativas, descartadas] = await Promise.all([
        chamar('entrada_painel', { dias }),
        chamar('entrada_listar', { filtro: base }),
        chamar('entrada_listar', { filtro: { ...base, situacao: 'descartada' } }),
      ]);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => {
    carregar();
    if (rota.consulta.get('novo') === '1') novo = true;
  });
  const refiltrar = () => { sel = []; carregar(); };
  /** Trocar de aba só filtra aqui; a seleção de linhas recomeça. */
  const trocarAba = (s: SituacaoEntrada | '') => { sel = []; situacao = s; };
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

<MoldeLista titulo="Entradas" semFicha
  explicacao="Quem procurou o escritório (site, WhatsApp, telefone, indicação). Responda em até 2 horas e transforme em oportunidade."
  bind:busca={texto} dicaBusca="Buscar por nome, telefone, e-mail ou mensagem" onbuscar={refiltrar} {abas} bind:aba={situacao}>
  {#snippet numeros()}
    {#if painel}
      {@const tot = painel.canais.reduce((a, c) => ({ e: a.e + c.entradas, r: a.r + c.rapidas, o: a.o + c.oportunidades }), { e: 0, r: 0, o: 0 })}
      <!-- 2.43 (F4-R08): cada número abre a lista dele (a aba da lista abaixo). "Vendas" e "Custo
           por venda" saíram daqui: não têm lista nesta tela; os números por canal ficam na tabela de canais -->
      <div class="grid grid-cols-1 gap-3 sm:grid-cols-3" data-numeros>
        <Kpi rotulo="Sem resposta" valor={inteiro(painel.sem_resposta)} detalhe={painel.atrasados ? `${inteiro(painel.atrasados)} há mais de 2 horas` : 'nenhum atrasado'} tom={painel.atrasados ? 'perigo' : painel.sem_resposta ? 'alerta' : 'ok'} onclick={() => trocarAba('nova')} />
        <Kpi rotulo={`Chegaram (${dias} dias)`} valor={inteiro(tot.e)} detalhe={tot.e ? `${Math.round((100 * tot.r) / tot.e)}% respondidos em até 2 h` : ''} onclick={() => trocarAba('')} />
        <Kpi rotulo="Viraram oportunidade" valor={inteiro(tot.o)} detalhe={tot.e ? `${Math.round((100 * tot.o) / tot.e)}% dos contatos` : ''} onclick={() => trocarAba('oportunidade')} />
      </div>
    {/if}
  {/snippet}
  {#snippet filtros()}
    <select class="input w-48" bind:value={canal} onchange={refiltrar} aria-label="Canal">
      <option value="">Todos os canais</option>
      {#each Object.entries(CANAIS_ENTRADA) as [k, v] (k)}<option value={k}>{v}</option>{/each}
    </select>
    <select class="input w-36" bind:value={dias} onchange={refiltrar} aria-label="Período">
      <option value={7}>7 dias</option><option value={30}>30 dias</option><option value={90}>90 dias</option><option value={365}>12 meses</option>
    </select>
  {/snippet}
  {#snippet outras()}<button class="btn" onclick={() => (custos = true)}>Custos de anúncio</button>{/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => (novo = true)}>Registrar contato</button>{/snippet}
  {#snippet resumo()}{inteiro(lista?.length ?? 0)} contato(s){/snippet}
    <div class="flex flex-wrap items-center gap-1.5 border-b border-borda bg-superficie-2 px-3 py-2 t-legenda">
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
                <td class="t-legenda"><div>{dataHora(e.recebido_em)}</div><div class="text-texto-3">{canalRot(e.canal)}{e.anuncio ? ` · ${e.anuncio}` : ''}</div></td>
                <td>
                  <div class="font-medium">{e.nome ?? e.empresa_nome ?? '—'}</div>
                  <div class="t-legenda text-texto-3">{[e.nome ? e.empresa_nome : null, e.telefone ? telefone(e.telefone) : null, e.email, e.cidade].filter(Boolean).join(' · ')}</div>
                </td>
                <td><div class="line-clamp-2 max-w-sm t-legenda" title={e.mensagem ?? ''}>{e.servico_nome ? `${e.servico_nome}: ` : ''}{e.mensagem ?? ''}</div></td>
                <td>
                  <Badge texto={SITUACOES[e.situacao] ?? e.situacao} tom={TOM[e.situacao] ?? 'cinza'} />
                  {#if e.situacao === 'nova'}<div class="t-legenda text-texto-3">{relativo(e.recebido_em)}</div>{/if}
                  {#if e.oportunidade_id}<div class="t-legenda"><a class="link" href="#/oportunidades/{e.oportunidade_id}">{e.oportunidade_codigo}</a> · {rotulo(ESTAGIOS, e.oportunidade_estagio)}</div>{/if}
                  {#if e.motivo}<div class="max-w-[10rem] truncate t-legenda text-texto-3">{e.motivo}</div>{/if}
                </td>
                <td class="num t-legenda {e.minutos_resposta !== null && e.minutos_resposta > 120 ? 'text-alerta' : ''}">{tempo(e.minutos_resposta)}</td>
                <td><div class="flex flex-col items-end gap-1">
                  {#if e.situacao === 'nova' && e.tarefa_id}<button class="btn btn-sm" onclick={() => abrirResposta(e)}>Responder</button>{/if}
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
  {#snippet depois()}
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
  {/snippet}
</MoldeLista>

<FormEntrada bind:aberto={novo} onsalvo={carregar} />
<MensagemTarefa bind:aberto={responder} {tarefa} onmudou={carregar} />
{#if converter}<ConverterEntrada entrada={converter} onfechar={() => (converter = null)} />{/if}
{#if custos && painel}<CustosCanal bind:aberto={custos} lista={painel.custos} onmudou={carregar} />{/if}

<FormModal bind:aberto={abrirDescarte} titulo={`Descartar ${inteiro(n)} contato(s)`} largura="max-w-md" form={formDescarte} rotulo="Descartar" tom="perigo" classe="">
  <Campo rotulo="Por quê"><input class="input" bind:value={motivo} placeholder="ex.: spam, engano, fora da região" /></Campo>
</FormModal>
