<script lang="ts">
  // Documentos (GED, 1.1): todos os documentos da empresa — ART, laudos, projetos, contratos
  // assinados, certificados, licenças — com busca (título, nº, código, arquivo, de quem), filtro por
  // tipo e pela validade. Os que vencem primeiro ficam no alto. "Novo documento" cadastra a ficha e
  // anexa o arquivo; clicar abre o documento com as revisões.
  import { untrack } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoDocumento, TipoUsado } from '../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import NovoDocumento from '../ui/NovoDocumento.svelte';
  import { deQuem, SITUACAO, tipoCurto } from './documentos/comum';

  let lista = $state<ResumoDocumento[] | null>(null);
  let busca = $state('');
  let tipo = $state('');
  let situacao = $state('');
  let novo = $state(false);
  // os tipos do filtro: os do ERP e os escritos (1.3)
  let tipos = $state<TipoUsado[]>([]);
  $effect(() => {
    chamar('documento_tipos').then((l) => (tipos = l), tratarErro);
  });
  let espera: ReturnType<typeof setTimeout> | undefined;

  async function carregar() {
    try {
      const arquivados = situacao === 'arquivados';
      lista = await chamar('documento_listar', { busca, tipo: tipo || null, situacao: arquivados ? null : situacao || null, arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void tipo;
    void situacao;
    untrack(carregar);
  });
  const abas = [
    { id: '', rotulo: 'Todos' }, { id: 'vencido', rotulo: 'Vencidos' }, { id: 'vencendo', rotulo: 'Vencem em 30 dias' },
    { id: 'valido', rotulo: 'Válidos' }, { id: 'sem_validade', rotulo: 'Sem validade' }, { id: 'arquivados', rotulo: 'Arquivados' },
  ];
</script>

<div class="w-full space-y-3 px-6 py-5">
  <div class="flex flex-wrap items-center gap-3">
    <h1 class="text-lg font-semibold">Documentos</h1>
    <div class="ml-auto flex flex-wrap items-center gap-2">
      <select class="input w-56" bind:value={tipo} aria-label="Tipo">
        <option value="">Todos os tipos</option>
        {#each tipos as t (t.valor)}<option value={t.valor}>{t.rotulo}</option>{/each}
      </select>
      <input class="input w-96" placeholder="Buscar por título, número, cliente ou arquivo" bind:value={busca}
        oninput={() => { clearTimeout(espera); espera = setTimeout(carregar, 300); }} />
      <button class="btn btn-primario" onclick={() => (novo = true)}>Novo documento</button>
    </div>
  </div>
  <Abas {abas} bind:atual={situacao} />
  <section class="card">
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      <Vazio titulo={busca || tipo || situacao ? 'Nada encontrado' : 'Nenhum documento ainda'}
        texto={busca || tipo || situacao ? '' : 'Guarde aqui as ART, os laudos, os projetos, os contratos assinados e as certidões, com a validade e as revisões. Também dá para anexar pelo cliente, pelo contrato e pela OS.'}>
        {#snippet acao()}{#if !busca && !tipo && !situacao}<button class="btn btn-primario" onclick={() => (novo = true)}>Novo documento</button>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Tipo</th><th>Título</th><th>De quem</th><th>Vale até</th><th>Arquivo</th><th>Código</th></tr></thead>
          <tbody>
            {#each lista as d (d.id)}
              <tr class="clicavel" onclick={() => ir(`/documentos/${d.id}`)}>
                <td class="whitespace-nowrap text-[12px]">{tipoCurto(d.dados.tipo)}</td>
                <td class="font-medium">{d.dados.titulo}{#if d.dados.numero}<span class="ml-1 text-[11px] font-normal text-texto-3">nº {d.dados.numero}</span>{/if}</td>
                <td class="text-[12px]">{deQuem(d)}</td>
                <td class="whitespace-nowrap text-[12px]">
                  {d.dados.validade ? dataBr(d.dados.validade) : ''}
                  {#if d.situacao !== 'valido' && d.situacao !== 'sem_validade'}<Badge texto={SITUACAO[d.situacao][0]} tom={SITUACAO[d.situacao][1]} />{/if}
                </td>
                <td class="text-[12px]">{#if d.arquivo}{d.arquivo}{#if d.revisoes > 1}<span class="ml-1 text-texto-3">(rev. {d.revisoes})</span>{/if}{:else}<span class="text-alerta">sem arquivo</span>{/if}</td>
                <td class="font-mono text-[12px] whitespace-nowrap">{d.codigo}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
</div>

<NovoDocumento bind:aberto={novo} onsalvo={(d) => ir(`/documentos/${d.resumo.id}`)} />
