<script lang="ts">
  // O regime tributário da empresa, com a data de início: Simples (anexo, fator R) ou lucro presumido,
  // e se a receita conta pela competência ou pelo caixa. Mudou de regime? Cadastre o novo a partir do
  // mês da mudança: os meses de antes continuam apurados pelo antigo.
  import type { BaseApuracao, DadosRegime, Regime, RegimeTributario, TabelasFiscais } from '../../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, mesAtual } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import { diaUm } from '../../comum';
  import { chamar, contexto, executar, tratar } from '../../contexto';

  let { tabelas = $bindable() }: { tabelas: TabelasFiscais } = $props();
  let editando = $state<{ id: number | null; d: DadosRegime; mes: string } | null>(null);

  function novo() {
    const atual = tabelas.regimes[0];
    editando = {
      id: null,
      mes: mesAtual(),
      d: { vigente_desde: null, regime: (atual?.regime ?? 'simples') as RegimeTributario, anexo: atual?.anexo ?? 'III', fator_r: atual?.fator_r ?? false, apuracao: (atual?.apuracao ?? 'competencia') as BaseApuracao, inicio_atividade: atual?.inicio_atividade ?? null, observacoes: null },
    };
  }
  function editar(r: Regime) {
    editando = { id: r.id, mes: r.vigente_desde.slice(0, 7), d: { vigente_desde: r.vigente_desde, regime: r.regime as RegimeTributario, anexo: r.anexo, fator_r: r.fator_r, apuracao: r.apuracao as BaseApuracao, inicio_atividade: r.inicio_atividade, observacoes: r.observacoes } };
  }
  async function arquivar(r: Regime) {
    const t = await executar('fin_fiscal_arquivar', { tabela: 'regime', id: r.id }, 'Regime arquivado');
    if (t) tabelas = t;
  }
  const form = new Formulario(async () => {
    if (!editando) return;
    const d = { ...$state.snapshot(editando.d), vigente_desde: diaUm(editando.mes) };
    tabelas = await chamar('fin_regime_salvar', { id: editando.id, dados: d });
    contexto().ok('Regime salvo');
    editando = null;
  }, tratar);
  const nome = (r: Regime) => (r.regime === 'simples' ? `Simples Nacional · Anexo ${r.fator_r ? 'III ou V (fator R)' : r.anexo}` : 'Lucro presumido');
</script>

<div class="flex justify-end"><button class="btn btn-primario" onclick={novo}>{tabelas.regimes.length ? 'Mudou de regime' : 'Cadastrar o regime'}</button></div>
<section class="card">
  <table class="tabela">
    <thead><tr><th>A partir de</th><th>Regime</th><th>Receita conta pela</th><th>Início da atividade</th><th></th></tr></thead>
    <tbody>
      {#each tabelas.regimes as r (r.id)}
        <tr>
          <td class="whitespace-nowrap">{dataBr(r.vigente_desde)}</td>
          <td class="font-medium">{nome(r)}</td>
          <td class="text-[12px]">{r.apuracao === 'caixa' ? 'data do recebimento' : 'competência da nota'}</td>
          <td class="text-[12px]">{r.inicio_atividade ? dataBr(r.inicio_atividade) : '—'}</td>
          <td class="text-right whitespace-nowrap"><button class="btn btn-sm" onclick={() => editar(r)}>Editar</button> <button class="btn btn-fantasma btn-sm" onclick={() => arquivar(r)}>Arquivar</button></td>
        </tr>
      {:else}
        <tr><td colspan="5" class="py-4 text-center text-[13px] text-texto-3">Cadastre o regime da empresa para o programa calcular os impostos.</td></tr>
      {/each}
    </tbody>
  </table>
</section>
<p class="text-[11px] text-texto-3">Serviços de engenharia costumam ser do Anexo V com o fator R (folha de 12 meses de 28 % ou mais da receita leva ao Anexo III). Marque como pró-labore e salários as categorias da folha no plano de contas (no ERP: Configurações → Financeiro). Confirme o seu enquadramento com o contador.</p>

{#if editando}
  <FormModal bind:aberto={() => editando !== null, (v) => { if (!v) editando = null; }} titulo={editando.id ? 'Editar o regime' : 'Regime a partir de um mês'} {form}>
    <Campo rotulo="A partir de" obrigatorio erro={form.de('vigente_desde', 'Informe o mês')}><input class="input" type="month" bind:value={editando.mes} /></Campo>
    <Campo rotulo="Regime"><select class="input" bind:value={editando.d.regime}><option value="simples">Simples Nacional</option><option value="presumido">Lucro presumido</option></select></Campo>
    {#if editando.d.regime === 'simples'}
      <Campo rotulo="Anexo" erro={form.de('anexo', 'Escolha')}><select class="input" value={editando.d.anexo ?? ''} onchange={(e) => editando && (editando.d.anexo = e.currentTarget.value)}><option value="III">III</option><option value="IV">IV</option><option value="V">V</option></select></Campo>
      <label class="flex items-center gap-2 self-end text-[13px]"><input type="checkbox" bind:checked={editando.d.fator_r} /> Sujeito ao fator R (III ou V pela folha)</label>
    {/if}
    <Campo rotulo="A receita conta pela"><select class="input" bind:value={editando.d.apuracao}><option value="competencia">Competência da nota</option><option value="caixa">Data do recebimento</option></select></Campo>
    <Campo rotulo="Início da atividade" dica="Para a receita de 12 meses do primeiro ano"><input class="input" type="date" value={editando.d.inicio_atividade ?? ''} onchange={(e) => editando && (editando.d.inicio_atividade = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="Observações" classe="inteiro"><input class="input" value={editando.d.observacoes ?? ''} oninput={(e) => editando && (editando.d.observacoes = e.currentTarget.value || null)} /></Campo>
  </FormModal>
{/if}
