<script lang="ts">
  // Setores da cidade (fase 24, F24-R06): para a cidade escolhida, os setores (classes do CNAE) com mais
  // empregados (RAIS), o saldo de empregos de 12 meses (Novo Caged) e os acidentes de trabalho comunicados ao
  // INSS (CAT). Mostra onde há muita gente trabalhando e muito acidente: onde a segurança do trabalho tem mais
  // procura. As bases vêm de Configurações › Bases públicas ("Empregos por setor" e "Acidentes de trabalho").
  // No molde de lista; as abas só trocam a ordem, e a busca filtra pelo código ou pelo nome do setor.
  import { chamar, tratarErro } from '$lib/api';
  import { inteiro } from '$lib/formato';
  import type { PainelSetores, SetorDaCidade } from '$lib/tipos';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import { taxaPorMil, ordenarSetores, type OrdemSetores } from './setores';

  /** Linhas mostradas (o resto aparece pela busca). */
  const LIMITE = 100;

  let p = $state<PainelSetores | null>(null);
  let aba = $state<string>('empregados');
  let texto = $state('');
  let cidade = $state<number | null>(null);

  async function carregar() {
    try {
      p = await chamar('bases_setores', { municipio: cidade });
      cidade = p.municipio;
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    carregar();
  });

  /** "4120" → "41.20", como o CNAE escreve a classe. */
  const codigo = (c: string) => `${c.slice(0, 2)}.${c.slice(2)}`;
  const filtrados = $derived.by(() => {
    const t = texto.trim().toLowerCase();
    const l = (p?.setores ?? []).filter((s) => !t || s.cnae.startsWith(t.replace(/\D/g, '') || '§') || (s.descricao ?? '').toLowerCase().includes(t));
    return ordenarSetores(l, aba as OrdemSetores);
  });
  const total = (f: (s: SetorDaCidade) => number) => (p?.setores ?? []).reduce((a, s) => a + f(s), 0);
  const abas = $derived([
    { id: 'empregados', rotulo: 'Mais empregados', contagem: (p?.setores ?? []).filter((s) => s.vinculos > 0).length },
    { id: 'acidentes', rotulo: 'Mais acidentes', contagem: (p?.setores ?? []).filter((s) => s.acidentes > 0).length },
    { id: 'taxa', rotulo: 'Mais acidentes por empregado', contagem: (p?.setores ?? []).filter((s) => taxaPorMil(s) !== null).length },
    { id: 'crescendo', rotulo: 'Contratando mais', contagem: (p?.setores ?? []).filter((s) => s.saldo_12_meses > 0).length },
  ]);
  const nomeCidade = $derived(p?.cidades.find((c) => c.codigo === p?.municipio));
</script>

<MoldeLista titulo="Setores da cidade" semFicha
  explicacao="Os setores com mais empregados e mais acidentes de trabalho na cidade (RAIS, Novo Caged e CAT): onde a segurança do trabalho tem mais procura."
  bind:busca={texto} dicaBusca="Buscar setor pelo nome ou pelo código do CNAE" {abas} bind:aba>
  {#snippet numeros()}
    {#if p && p.cidades.length}
      <div class="flex flex-wrap items-end gap-4">
        <label class="t-legenda">
          <span class="rotulo">Cidade</span>
          <select class="input w-64" data-cidade bind:value={cidade}>
            {#each p.cidades as c (c.codigo)}<option value={c.codigo}>{c.nome}/{c.uf}</option>{/each}
          </select>
        </label>
        <div class="t-legenda"><div class="text-texto-3">Empregados</div><div class="t-cartao" data-total-vinculos>{inteiro(total((s) => s.vinculos))}</div></div>
        <div class="t-legenda"><div class="text-texto-3">Saldo de 12 meses</div><div class="t-cartao">{inteiro(total((s) => s.saldo_12_meses))}</div></div>
        <div class="t-legenda"><div class="text-texto-3">Acidentes em 12 meses</div><div class="t-cartao" data-total-acidentes>{inteiro(total((s) => s.acidentes))}</div></div>
      </div>
      <p class="mt-2 t-legenda text-texto-3">
        {p.referencia_emprego ? `Empregos: ${p.referencia_emprego}` : 'Empregos: base não importada'} ·
        {p.referencia_cat ? `Acidentes: ${p.referencia_cat}` : 'Acidentes: base não importada'}
      </p>
    {/if}
  {/snippet}
  {#snippet acao()}<a class="btn btn-primario" href="#/config?secao=bases">Atualizar as bases</a>{/snippet}
  {#snippet resumo()}{inteiro(filtrados.length)} setor(es){nomeCidade ? ` em ${nomeCidade.nome}/${nomeCidade.uf}` : ''}{/snippet}
  {#if !p}
    <Carregando />
  {:else if !p.cidades.length}
    <Vazio titulo="Nenhum dado de emprego ou de acidente"
      texto={'Em Configurações › Bases públicas, importe "Empregos por setor (RAIS e Novo Caged)" e "Acidentes de trabalho (CAT do INSS)".'} />
  {:else if !filtrados.length}
    <Vazio titulo="Nenhum setor aqui" texto="Mude a busca ou a aba." />
  {:else}
    <div class="overflow-x-auto">
      <table class="tabela" data-setores>
        <thead><tr><th>Setor (CNAE)</th><th class="num">Empregados</th><th class="num">Estabelecimentos</th><th class="num">Saldo 12 meses</th><th class="num">Acidentes</th><th class="num">Por mil empregados</th></tr></thead>
        <tbody>
          {#each filtrados.slice(0, LIMITE) as s (s.cnae)}
            {@const taxa = taxaPorMil(s)}
            <tr data-cnae={s.cnae}>
              <td class="t-legenda"><span class="text-texto-3">{codigo(s.cnae)}</span> {s.descricao ?? 'Classe sem nome'}</td>
              <td class="num t-legenda">{s.vinculos ? inteiro(s.vinculos) : '—'}</td>
              <td class="num t-legenda">{s.estabelecimentos ? inteiro(s.estabelecimentos) : '—'}</td>
              <td class="num t-legenda {s.saldo_12_meses > 0 ? 'text-ok' : s.saldo_12_meses < 0 ? 'text-perigo' : ''}">{s.saldo_12_meses > 0 ? '+' : ''}{inteiro(s.saldo_12_meses)}</td>
              <td class="num t-legenda">{s.acidentes ? inteiro(s.acidentes) : '—'}{#if s.obitos}<div class="text-perigo">{s.obitos} com morte</div>{/if}</td>
              <td class="num t-legenda">{taxa === null ? '—' : taxa.toLocaleString('pt-BR', { maximumFractionDigits: 1 })}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if filtrados.length > LIMITE}<p class="mt-2 t-legenda text-texto-3">Mostrando {LIMITE} de {inteiro(filtrados.length)}. Use a busca para achar os outros.</p>{/if}
    </div>
  {/if}
</MoldeLista>
