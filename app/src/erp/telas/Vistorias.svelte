<script lang="ts">
  // A aba Vistorias de Equipamentos (fase 31, F31-R01): as vistorias (as inspeções da fase 8) do período, com os
  // filtros por cliente, obra e equipamento, agrupadas por cliente, obra, equipamento ou mês (as abas). Os totais
  // ficam no alto. A linha abre a vistoria (a janela de sempre, `VerInspecao`). A ação principal gera o relatório do
  // período em PDF (F31-R02, `RelatorioVistorias`). As arquivadas ficam de fora (o servidor já tira).
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { Agrupar, PainelVistorias, ResumoEquipamento, ResumoObra, ResumoParceiro } from '../gerado/api';
  import { data as dataBr, hojeISO } from '$lib/formato';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Kpi from '$lib/ui/Kpi.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import RelatorioVistorias from './equipamentos/RelatorioVistorias.svelte';
  import VerInspecao from './equipamentos/VerInspecao.svelte';
  import { AGRUPAMENTOS, buscar, PERIODOS, periodo, type PeriodoRapido } from './equipamentos/vistorias';

  // o período começa no mês atual
  const inicio = periodo('mes', hojeISO());
  let de = $state(inicio.de);
  let ate = $state(inicio.ate);
  // a aba escolhida é o agrupamento
  let aba = $state<string>('cliente');
  const agrupar = $derived(aba as Agrupar);
  let parceiro = $state('');
  let obra = $state('');
  let equipamento = $state('');
  let busca = $state('');
  let painel = $state<PainelVistorias | null>(null);
  let vendo = $state<number | null>(null);
  let relatorio = $state(false);
  // sobe quando a vistoria aberta muda (arquivada): a lista vem de novo
  let versao = $state(0);

  // as opções dos filtros: os clientes, as obras e os equipamentos cadastrados
  let clientes = $state<ResumoParceiro[]>([]);
  let obras = $state<ResumoObra[]>([]);
  let equipamentos = $state<ResumoEquipamento[]>([]);
  onMount(() => {
    chamar('parceiro_listar', { papel: 'cliente' }).then((l) => (clientes = l), tratarErro);
    chamar('obra_listar', {}).then((l) => (obras = l), tratarErro);
    chamar('equipamento_listar', {}).then((l) => (equipamentos = l), tratarErro);
  });

  /** O filtro da tela, como o servidor pede (o mesmo vai para o relatório). */
  const filtro = $derived({
    de, ate, agrupar,
    parceiro_id: parceiro ? Number(parceiro) : null,
    obra_id: obra ? Number(obra) : null,
    equipamento_id: equipamento ? Number(equipamento) : null,
  });

  // o período, um filtro ou o agrupamento trocado pede a lista de novo
  $effect(() => {
    const f = filtro;
    void versao;
    if (!f.de || !f.ate) return;
    chamar('equipamento_vistorias', { filtro: f }).then((p) => (painel = p), tratarErro);
  });

  /** Escolhe um período rápido. */
  function rapido(p: PeriodoRapido) {
    ({ de, ate } = periodo(p, hojeISO()));
  }

  const grupos = $derived(painel ? buscar(painel.grupos, busca) : []);
  const t = $derived(painel?.totais);
  const quantas = $derived(grupos.reduce((n, g) => n + g.vistorias.length, 0));
</script>

<MoldeLista titulo="Vistorias" explicacao="As vistorias do período, agrupadas. A linha abre a vistoria; o relatório do período junta todas num PDF."
  bind:busca dicaBusca="Buscar código, equipamento, obra, cliente ou RT" abas={AGRUPAMENTOS} bind:aba>
  {#snippet numeros()}
    {#if t}
      <div class="grid grid-cols-2 gap-3 md:grid-cols-5" data-totais>
        <Kpi rotulo="Vistorias" valor={String(t.vistorias)} />
        <Kpi rotulo="Equipamentos" valor={String(t.equipamentos)} />
        <Kpi rotulo="Itens não conformes" valor={String(t.nao_conformes)} tom={t.nao_conformes ? 'perigo' : 'normal'} />
        <Kpi rotulo="Pendências abertas" valor={String(t.pendencias_abertas)} tom={t.pendencias_abertas ? 'alerta' : 'normal'} />
        <Kpi rotulo="Pendências corrigidas" valor={String(t.pendencias_corrigidas)} tom={t.pendencias_corrigidas ? 'ok' : 'normal'} />
      </div>
    {/if}
  {/snippet}
  {#snippet filtros()}
    <div class="flex flex-wrap items-center gap-2" data-filtros>
      <label class="flex items-center gap-1 t-legenda text-texto-2">De <input type="date" class="input w-36" bind:value={de} data-de /></label>
      <label class="flex items-center gap-1 t-legenda text-texto-2">até <input type="date" class="input w-36" bind:value={ate} data-ate /></label>
      <select class="input w-40" aria-label="Período rápido" onchange={(e) => { const v = e.currentTarget.value; if (v) rapido(v as PeriodoRapido); e.currentTarget.value = ''; }}>
        <option value="">Período rápido…</option>
        {#each PERIODOS as [id, rotulo] (id)}<option value={id}>{rotulo}</option>{/each}
      </select>
      <select class="input w-48" aria-label="Cliente" bind:value={parceiro} data-filtro-cliente>
        <option value="">Todos os clientes</option>
        {#each clientes as c (c.id)}<option value={String(c.id)}>{c.nome_fantasia || c.nome}</option>{/each}
      </select>
      <select class="input w-48" aria-label="Obra" bind:value={obra} data-filtro-obra>
        <option value="">Todas as obras</option>
        {#each obras as o (o.id)}<option value={String(o.id)}>{o.dados.nome}</option>{/each}
      </select>
      <select class="input w-48" aria-label="Equipamento" bind:value={equipamento} data-filtro-equipamento>
        <option value="">Todos os equipamentos</option>
        {#each equipamentos as e (e.id)}<option value={String(e.id)}>{e.identificacao} · {e.codigo}</option>{/each}
      </select>
    </div>
  {/snippet}
  {#snippet acao()}
    <button class="btn btn-primario" disabled={!painel?.totais.vistorias} onclick={() => (relatorio = true)} data-relatorio-periodo>Relatório do período</button>
  {/snippet}
  {#snippet resumo()}{quantas} vistoria{quantas === 1 ? '' : 's'} · {dataBr(de)} a {dataBr(ate)}{/snippet}

  {#if !painel}
    <Carregando />
  {:else if !grupos.length}
    <Vazio titulo={busca ? 'Nada encontrado' : 'Nenhuma vistoria no período'} texto={busca ? '' : 'Troque o período ou os filtros. As vistorias chegam do Eng Campo ou são lançadas na ficha do equipamento.'} />
  {:else}
    <div class="overflow-x-auto">
      <table class="tabela" data-vistorias>
        <thead>
          <tr><th>Data</th><th>Código</th><th>Equipamento</th><th>Obra</th><th>Cliente</th><th>RT</th><th class="num">Itens C / NC / NA</th><th class="num">Pendências</th></tr>
        </thead>
        {#each grupos as g (g.chave)}
          <tbody data-grupo={g.chave}>
            <tr class="bg-superficie-2">
              <td colspan="8" class="font-semibold first-letter:uppercase" data-titulo-grupo>{g.titulo} <span class="ml-1 font-mono t-legenda font-normal text-texto-3">{g.vistorias.length}</span></td>
            </tr>
            {#each g.vistorias as v (v.id)}
              <tr class="clicavel" onclick={() => (vendo = v.id)} data-vistoria={v.codigo}>
                <td class="t-legenda whitespace-nowrap">{dataBr(v.data)}</td>
                <td class="font-mono t-legenda">{v.codigo}</td>
                <td><span class="font-medium">{v.equipamento}</span> <span class="t-legenda text-texto-3">{v.tipo}</span></td>
                <td class="t-legenda">{v.obra}</td>
                <td class="t-legenda">{v.cliente}</td>
                <td class="t-legenda">{v.rt_nome ?? ''}</td>
                <td class="num t-legenda whitespace-nowrap">{v.conformes} / <span class={v.nao_conformes ? 'font-semibold text-perigo' : ''}>{v.nao_conformes}</span> / {v.nao_se_aplica}</td>
                <td class="num t-legenda whitespace-nowrap">
                  {#if v.pendencias_abertas}<span class="text-alerta">{v.pendencias_abertas} {v.pendencias_abertas === 1 ? 'abriu' : 'abriram'}</span>{/if}
                  {#if v.pendencias_abertas && v.pendencias_corrigidas} · {/if}
                  {#if v.pendencias_corrigidas}<span class="text-ok">{v.pendencias_corrigidas} corrigida{v.pendencias_corrigidas === 1 ? '' : 's'}</span>{/if}
                  {#if !v.pendencias_abertas && !v.pendencias_corrigidas}<span class="text-texto-3">—</span>{/if}
                </td>
              </tr>
            {/each}
          </tbody>
        {/each}
      </table>
    </div>
  {/if}
</MoldeLista>

<VerInspecao bind:id={vendo} onmudou={() => versao++} />
<RelatorioVistorias bind:aberto={relatorio} {filtro} total={painel?.totais.vistorias ?? 0} />
