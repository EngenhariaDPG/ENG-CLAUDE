<script lang="ts">
  // As faixas do Simples Nacional por anexo (receita de 12 meses até, alíquota nominal, parcela a
  // deduzir), com a data de início. Tabela nova? "Nova linha" em cada faixa, com a data dela.
  import type { DadosFaixa, Faixa, TabelasFiscais } from '../../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, hojeISO, moeda } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import { percentual } from '../../comum';
  import { chamar, contexto, executar, tratar } from '../../contexto';

  let { tabelas = $bindable() }: { tabelas: TabelasFiscais } = $props();
  let editando = $state<{ id: number | null; d: DadosFaixa } | null>(null);
  const anexos = $derived([...new Set(tabelas.faixas.map((f) => f.anexo))]);

  const dados = (f: Faixa): DadosFaixa => ({ anexo: f.anexo, faixa: f.faixa, receita_ate: f.receita_ate, aliquota: f.aliquota, deduzir: f.deduzir, vigente_desde: f.vigente_desde });
  async function arquivar(f: Faixa) {
    const t = await executar('fin_fiscal_arquivar', { tabela: 'faixa_simples', id: f.id }, 'Faixa arquivada');
    if (t) tabelas = t;
  }
  const form = new Formulario(async () => {
    if (!editando) return;
    tabelas = await chamar('fin_faixa_salvar', { id: editando.id, dados: $state.snapshot(editando.d) });
    contexto().ok('Faixa salva');
    editando = null;
  }, tratar);
</script>

{#each anexos as anexo (anexo)}
  <section class="card">
    <div class="card-titulo">Anexo {anexo}</div>
    <table class="tabela">
      <thead><tr><th>Desde</th><th>Faixa</th><th class="text-right">Receita de 12 meses até</th><th class="text-right">Alíquota nominal</th><th class="text-right">Parcela a deduzir</th><th></th></tr></thead>
      <tbody>
        {#each tabelas.faixas.filter((f) => f.anexo === anexo) as f (f.id)}
          <tr>
            <td class="text-[12px]">{dataBr(f.vigente_desde)}</td>
            <td>{f.faixa}ª</td>
            <td class="num text-right">{moeda(f.receita_ate)}</td>
            <td class="num text-right">{percentual(f.aliquota)}</td>
            <td class="num text-right">{moeda(f.deduzir)}</td>
            <td class="text-right whitespace-nowrap">
              <button class="btn btn-sm" onclick={() => (editando = { id: null, d: { ...dados(f), vigente_desde: hojeISO() } })}>Nova linha</button>
              <button class="btn btn-sm" onclick={() => (editando = { id: f.id, d: dados(f) })}>Editar</button>
              <button class="btn btn-fantasma btn-sm" onclick={() => arquivar(f)}>Arquivar</button>
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{/each}
<p class="text-[11px] text-texto-3">Tabelas da Lei Complementar 123/2006 (redação da LC 155/2016, desde 1º/1/2018). Alíquota efetiva = (receita de 12 meses × nominal − parcela a deduzir) ÷ receita de 12 meses.</p>

{#if editando}
  <FormModal bind:aberto={() => editando !== null, (v) => { if (!v) editando = null; }} titulo={editando.id ? 'Editar a faixa' : 'Faixa a partir de uma data'} {form}>
    <Campo rotulo="Vale a partir de" obrigatorio erro={form.de('vigente_desde', 'Informe a data')}><input class="input" type="date" value={editando.d.vigente_desde ?? ''} onchange={(e) => editando && (editando.d.vigente_desde = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="Anexo"><select class="input" bind:value={editando.d.anexo}><option value="III">III</option><option value="IV">IV</option><option value="V">V</option></select></Campo>
    <Campo rotulo="Faixa" erro={form.de('faixa', '1 a 6')}><input class="input num" type="number" min="1" max="6" bind:value={editando.d.faixa} /></Campo>
    <Campo rotulo="Receita de 12 meses até (R$)" erro={form.de('receita_ate', 'Informe')}><input class="input num" inputmode="decimal" bind:value={editando.d.receita_ate} /></Campo>
    <Campo rotulo="Alíquota nominal (%)" erro={form.de('aliquota', '0 a 99,99')}><input class="input num" inputmode="decimal" bind:value={editando.d.aliquota} /></Campo>
    <Campo rotulo="Parcela a deduzir (R$)"><input class="input num" inputmode="decimal" bind:value={editando.d.deduzir} /></Campo>
  </FormModal>
{/if}
