<script lang="ts">
  // Os tributos sobre a receita (PIS, COFINS, ISS, IRPJ, CSLL do presumido; os de todo regime, como a
  // CBS e o IBS da reforma, quando chegarem) e as retenções na nota. Cada linha vale a partir de uma
  // data: lei nova = "Nova linha" com o mesmo código e a data nova; a antiga continua valendo para trás.
  import type { DadosRetencao, DadosTributo, Retencao, TabelasFiscais, Tributo } from '../../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, hojeISO, moeda } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import { percentual } from '../../comum';
  import { chamar, contexto, executar, tratar } from '../../contexto';

  let { tabelas = $bindable() }: { tabelas: TabelasFiscais } = $props();
  let trib = $state<{ id: number | null; d: DadosTributo } | null>(null);
  let ret = $state<{ id: number | null; d: DadosRetencao } | null>(null);
  const REGIMES: Record<string, string> = { presumido: 'Presumido', simples: 'Simples (além do DAS)', todos: 'Todos' };

  function dadosTributo(t: Tributo | null): DadosTributo {
    return t
      ? { codigo: t.codigo, nome: t.nome, regime: t.regime, periodo: t.periodo, aliquota: t.aliquota, presuncao: t.presuncao, receita_acima: t.receita_acima, base_isenta: t.base_isenta, vence_dia: t.vence_dia, vigente_desde: t.vigente_desde, observacoes: t.observacoes }
      : { codigo: '', nome: '', regime: 'todos', periodo: 'mensal', aliquota: '0', presuncao: '100', receita_acima: '0', base_isenta: '0', vence_dia: 25, vigente_desde: hojeISO(), observacoes: null };
  }
  function dadosRetencao(r: Retencao | null): DadosRetencao {
    return r
      ? { codigo: r.codigo, nome: r.nome, aliquota: r.aliquota, minimo: r.minimo, no_simples: r.no_simples, vigente_desde: r.vigente_desde, observacoes: r.observacoes }
      : { codigo: 'iss', nome: '', aliquota: '0', minimo: '0', no_simples: true, vigente_desde: hojeISO(), observacoes: null };
  }
  /** "Nova linha" a partir de uma existente: o mesmo código, a data de hoje. */
  const novaDe = <T extends { vigente_desde: string | null }>(d: T): T => ({ ...d, vigente_desde: hojeISO() });
  async function arquivar(tabela: string, id: number) {
    const t = await executar('fin_fiscal_arquivar', { tabela, id }, 'Linha arquivada');
    if (t) tabelas = t;
  }
  const formTrib = new Formulario(async () => {
    if (!trib) return;
    tabelas = await chamar('fin_tributo_salvar', { id: trib.id, dados: $state.snapshot(trib.d) });
    contexto().ok('Tributo salvo');
    trib = null;
  }, tratar);
  const formRet = new Formulario(async () => {
    if (!ret) return;
    tabelas = await chamar('fin_retencao_salvar', { id: ret.id, dados: $state.snapshot(ret.d) });
    contexto().ok('Retenção salva');
    ret = null;
  }, tratar);
</script>

<section class="card">
  <div class="card-titulo flex items-center">Tributos sobre a receita<button class="btn btn-sm ml-auto" onclick={() => (trib = { id: null, d: dadosTributo(null) })}>Novo tributo</button></div>
  <table class="tabela">
    <thead><tr><th>Desde</th><th>Tributo</th><th>Regime</th><th>Período</th><th class="text-right">Alíquota</th><th class="text-right">Presunção</th><th>Vence</th><th></th></tr></thead>
    <tbody>
      {#each tabelas.tributos as t (t.id)}
        <tr>
          <td class="text-[12px] whitespace-nowrap">{dataBr(t.vigente_desde)}</td>
          <td><div class="font-medium">{t.nome}</div><div class="text-[11px] text-texto-3">{t.codigo}{Number(t.base_isenta) ? ` · não paga até ${moeda(t.base_isenta)}` : ''}{Number(t.receita_acima) ? ` · receita acima de ${moeda(t.receita_acima)}` : ''}{t.observacoes ? ` · ${t.observacoes}` : ''}</div></td>
          <td class="text-[12px]">{REGIMES[t.regime] ?? t.regime}</td>
          <td class="text-[12px]">{t.periodo}</td>
          <td class="num text-right">{percentual(t.aliquota)}</td>
          <td class="num text-right">{percentual(t.presuncao)}</td>
          <td class="text-[12px]">dia {t.vence_dia}</td>
          <td class="text-right whitespace-nowrap">
            <button class="btn btn-sm" title="A mesma regra com outra alíquota a partir de uma data" onclick={() => (trib = { id: null, d: novaDe(dadosTributo(t)) })}>Nova linha</button>
            <button class="btn btn-sm" onclick={() => (trib = { id: t.id, d: dadosTributo(t) })}>Editar</button>
            <button class="btn btn-fantasma btn-sm" onclick={() => arquivar('tributo', t.id)}>Arquivar</button>
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>

<section class="card">
  <div class="card-titulo flex items-center">Retenções na nota<button class="btn btn-sm ml-auto" onclick={() => (ret = { id: null, d: dadosRetencao(null) })}>Nova retenção</button></div>
  <table class="tabela">
    <thead><tr><th>Desde</th><th>Retenção</th><th class="text-right">Alíquota</th><th class="text-right">Dispensada até</th><th>No Simples</th><th></th></tr></thead>
    <tbody>
      {#each tabelas.retencoes as r (r.id)}
        <tr>
          <td class="text-[12px] whitespace-nowrap">{dataBr(r.vigente_desde)}</td>
          <td><div class="font-medium">{r.nome}</div>{#if r.observacoes}<div class="text-[11px] text-texto-3">{r.observacoes}</div>{/if}</td>
          <td class="num text-right">{percentual(r.aliquota)}</td>
          <td class="num text-right">{Number(r.minimo) ? moeda(r.minimo) : '—'}</td>
          <td class="text-[12px]">{r.no_simples ? 'vale' : 'não se aplica'}</td>
          <td class="text-right whitespace-nowrap">
            <button class="btn btn-sm" onclick={() => (ret = { id: null, d: novaDe(dadosRetencao(r)) })}>Nova linha</button>
            <button class="btn btn-sm" onclick={() => (ret = { id: r.id, d: dadosRetencao(r) })}>Editar</button>
            <button class="btn btn-fantasma btn-sm" onclick={() => arquivar('retencao', r.id)}>Arquivar</button>
          </td>
        </tr>
      {/each}
    </tbody>
  </table>
</section>
<p class="text-[11px] text-texto-3">As tabelas vêm com as regras de partida; confira com o contador (o ISS, principalmente, muda de município para município).</p>

{#if trib}
  <FormModal bind:aberto={() => trib !== null, (v) => { if (!v) trib = null; }} titulo={trib.id ? 'Editar o tributo' : 'Tributo a partir de uma data'} form={formTrib}>
    <Campo rotulo="Vale a partir de" obrigatorio erro={formTrib.de('vigente_desde', 'Informe a data')}><input class="input" type="date" value={trib.d.vigente_desde ?? ''} onchange={(e) => trib && (trib.d.vigente_desde = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="Código" obrigatorio dica="O mesmo código substitui a linha antiga" erro={formTrib.de('codigo', 'Dê um código')}><input class="input" bind:value={trib.d.codigo} placeholder="cbs" /></Campo>
    <Campo rotulo="Nome" obrigatorio classe="inteiro" erro={formTrib.de('nome', 'Dê um nome')}><input class="input" bind:value={trib.d.nome} /></Campo>
    <Campo rotulo="Regime"><select class="input" bind:value={trib.d.regime}>{#each Object.entries(REGIMES) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select></Campo>
    <Campo rotulo="Período"><select class="input" bind:value={trib.d.periodo}><option value="mensal">Mensal</option><option value="trimestral">Trimestral</option></select></Campo>
    <Campo rotulo="Alíquota (%)" erro={formTrib.de('aliquota', '0 a 99,99')}><input class="input num" inputmode="decimal" bind:value={trib.d.aliquota} /></Campo>
    <Campo rotulo="Presunção (%)" dica="100 = a receita inteira" erro={formTrib.de('presuncao', '0,01 a 100')}><input class="input num" inputmode="decimal" bind:value={trib.d.presuncao} /></Campo>
    <Campo rotulo="Só a receita acima de (R$)"><input class="input num" inputmode="decimal" bind:value={trib.d.receita_acima} /></Campo>
    <Campo rotulo="Base que não paga (R$)" dica="O adicional do IRPJ: 60 mil no trimestre"><input class="input num" inputmode="decimal" bind:value={trib.d.base_isenta} /></Campo>
    <Campo rotulo="Vence no dia (do mês seguinte)" erro={formTrib.de('vence_dia', '1 a 31')}><input class="input num" type="number" min="1" max="31" bind:value={trib.d.vence_dia} /></Campo>
    <Campo rotulo="Observações" classe="inteiro"><input class="input" value={trib.d.observacoes ?? ''} oninput={(e) => trib && (trib.d.observacoes = e.currentTarget.value || null)} /></Campo>
  </FormModal>
{/if}
{#if ret}
  <FormModal bind:aberto={() => ret !== null, (v) => { if (!v) ret = null; }} titulo={ret.id ? 'Editar a retenção' : 'Retenção a partir de uma data'} form={formRet}>
    <Campo rotulo="Vale a partir de" obrigatorio erro={formRet.de('vigente_desde', 'Informe a data')}><input class="input" type="date" value={ret.d.vigente_desde ?? ''} onchange={(e) => ret && (ret.d.vigente_desde = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="Retenção"><select class="input" bind:value={ret.d.codigo}><option value="iss">ISS</option><option value="inss">INSS</option><option value="irrf">IR</option><option value="pcc">PIS/COFINS/CSLL</option></select></Campo>
    <Campo rotulo="Nome" obrigatorio classe="inteiro" erro={formRet.de('nome', 'Dê um nome')}><input class="input" bind:value={ret.d.nome} /></Campo>
    <Campo rotulo="Alíquota (%)" erro={formRet.de('aliquota', '0 a 99,99')}><input class="input num" inputmode="decimal" bind:value={ret.d.aliquota} /></Campo>
    <Campo rotulo="Dispensada até (R$)"><input class="input num" inputmode="decimal" bind:value={ret.d.minimo} /></Campo>
    <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={ret.d.no_simples} /> Vale também quando a empresa está no Simples</label>
    <Campo rotulo="Observações" classe="inteiro"><input class="input" value={ret.d.observacoes ?? ''} oninput={(e) => ret && (ret.d.observacoes = e.currentTarget.value || null)} /></Campo>
  </FormModal>
{/if}
