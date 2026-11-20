<script lang="ts">
  // Documentos (GED, 1.1): todos os documentos da empresa — ART, laudos, projetos, contratos
  // assinados, certificados, licenças — com busca (título, nº, código, arquivo, de quem), filtro por
  // tipo e pela validade. Os que vencem primeiro ficam no alto. "Novo documento" cadastra a ficha e
  // anexa o arquivo; clicar abre o documento com as revisões.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoDocumento, TipoUsado } from '../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import NovoDocumento from '../ui/NovoDocumento.svelte';
  import { deQuem, SITUACAO, tipoCurto } from './documentos/comum';

  let lista = $state<ResumoDocumento[] | null>(null);
  let busca = $state('');
  let tipo = $state('');
  let situacao = $state('');
  let arquivados = $state(false);
  let novo = $state(false);
  // os tipos do filtro: os do ERP e os escritos (1.3)
  let tipos = $state<TipoUsado[]>([]);
  $effect(() => {
    chamar('documento_tipos').then((l) => (tipos = l), tratarErro);
  });

  /** Carrega todos do tipo (a busca, o tipo e "ver arquivados" vão ao servidor); a situação filtra
   * aqui, para cada aba mostrar a contagem. */
  async function carregar() {
    try {
      lista = await chamar('documento_listar', { busca, tipo: tipo || null, situacao: null, arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  const ROTULOS: [string, string][] = [['', 'Todos'], ['vencido', 'Vencidos'], ['vencendo', 'Vencem em 30 dias'], ['valido', 'Válidos'], ['sem_validade', 'Sem validade']];
  const abas = $derived(ROTULOS.map(([id, rotulo]) => ({ id, rotulo, contagem: (lista ?? []).filter((d) => !id || d.situacao === id).length })));
  const vistos = $derived((lista ?? []).filter((d) => !situacao || d.situacao === situacao));
</script>

<MoldeLista titulo="Documentos" explicacao="ART, laudos, projetos, contratos assinados e licenças, com a validade; os que vencem primeiro ficam no alto. A linha abre o documento."
  bind:busca dicaBusca="Buscar por título, número, cliente ou arquivo" onbuscar={carregar} {abas} bind:aba={situacao}>
  {#snippet filtros()}
    <select class="input w-56" bind:value={tipo} onchange={carregar} aria-label="Tipo">
      <option value="">Todos os tipos</option>
      {#each tipos as t (t.valor)}<option value={t.valor}>{t.rotulo}</option>{/each}
    </select>
    <label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivados} onchange={carregar} /> Ver arquivados</label>
  {/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => (novo = true)}>Novo documento</button>{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !vistos.length}
      <Vazio titulo={busca || tipo || situacao ? 'Nada encontrado' : 'Nenhum documento ainda'}
        texto={busca || tipo || situacao ? '' : 'Guarde aqui as ART, os laudos, os projetos, os contratos assinados e as certidões, com a validade e as revisões. Também dá para anexar pelo cliente, pelo contrato e pela OS.'}>
        {#snippet acao()}{#if !busca && !tipo && !situacao}<button class="btn" onclick={() => (novo = true)}>Novo documento</button>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Tipo</th><th>Título</th><th>De quem</th><th>Vale até</th><th>Arquivo</th><th>Código</th></tr></thead>
          <tbody>
            {#each vistos as d (d.id)}
              <tr class="clicavel" onclick={() => ir(`/documentos/${d.id}`)}>
                <td class="whitespace-nowrap t-legenda">{tipoCurto(d.dados.tipo)}</td>
                <td class="font-medium">{d.dados.titulo}{#if d.dados.numero}<span class="ml-1 t-legenda font-normal text-texto-3">nº {d.dados.numero}</span>{/if}</td>
                <td class="t-legenda">{deQuem(d)}</td>
                <td class="whitespace-nowrap t-legenda">
                  {d.dados.validade ? dataBr(d.dados.validade) : ''}
                  {#if d.situacao !== 'valido' && d.situacao !== 'sem_validade'}<Badge texto={SITUACAO[d.situacao][0]} tom={SITUACAO[d.situacao][1]} />{/if}
                </td>
                <td class="t-legenda">{#if d.arquivo}{d.arquivo}{#if d.revisoes > 1}<span class="ml-1 text-texto-3">(rev. {d.revisoes})</span>{/if}{:else}<span class="text-alerta">sem arquivo</span>{/if}</td>
                <td class="font-mono t-legenda whitespace-nowrap">{d.codigo}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
</MoldeLista>

<NovoDocumento bind:aberto={novo} onsalvo={(d) => ir(`/documentos/${d.resumo.id}`)} />
