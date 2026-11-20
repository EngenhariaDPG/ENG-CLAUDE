<script lang="ts">
  // Campanhas de prospecção: cada uma com o andamento dos leads. No molde de lista desde a 2.45
  // [F6-R02]: a busca e as abas da situação filtram aqui (a lista é curta).
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { aoNovo } from '$lib/atalhos';
  import type { Campanha } from '$lib/tipos';
  import { CANAIS, data, inteiro, rotulo, STATUS_CAMPANHA, tom } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Icone from '$lib/ui/Icone.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import StatusFila from '../StatusFila.svelte';

  let lista = $state<Campanha[] | null>(null);
  let arquivadas = $state(false);
  let busca = $state('');
  let status = $state('');

  async function carregar() {
    try {
      lista = await chamar('campanha_listar', { filtro: { incluir_arquivadas: arquivadas } });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => {
    carregar();
    return aoNovo(() => ir('/campanhas/nova'));
  });

  const naBusca = (c: Campanha) => `${c.nome} ${c.codigo}`.toLowerCase().includes(busca.trim().toLowerCase());
  const abas = $derived([
    { id: '', rotulo: 'Todas', contagem: (lista ?? []).filter(naBusca).length },
    ...(Object.entries(STATUS_CAMPANHA) as [string, string][]).map(([id, r]) => ({ id, rotulo: r, contagem: (lista ?? []).filter((c) => naBusca(c) && c.status === id).length })),
  ]);
  const vistos = $derived((lista ?? []).filter((c) => naBusca(c) && (!status || c.status === status)));

  function pct(c: Campanha, n: number) {
    return c.numeros.total ? (n / c.numeros.total) * 100 : 0;
  }
</script>

<MoldeLista titulo="Campanhas"
  explicacao="Empresas de um setor numa região: a IA pesquisa cada uma e escreve o primeiro contato. A linha abre a campanha."
  bind:busca dicaBusca="Buscar pelo nome ou código" {abas} bind:aba={status}>
  {#snippet numeros()}<StatusFila onmudou={carregar} />{/snippet}
  {#snippet filtros()}<label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivadas} onchange={carregar} /> Ver arquivadas</label>{/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => ir('/campanhas/nova')}><Icone nome="mais" tamanho={14} />Nova campanha</button>{/snippet}
  {#if !lista}
    <Carregando />
  {:else if !vistos.length}
    <Vazio titulo={busca || status ? 'Nada encontrado' : 'Nenhuma campanha ainda'} texto={busca || status ? '' : 'Escolha estados, cidades e atividades (CNAE); o Eng monta a lista de empresas pela base da Receita e a IA prepara cada abordagem.'} />
  {:else}
    <div class="divide-y divide-borda">
      {#each vistos as c (c.id)}
        <button class="block w-full px-4 py-3 text-left transition-colors hover:bg-superficie-2" onclick={() => ir(`/campanhas/${c.id}`)} data-linha>
          <div class="flex flex-wrap items-center gap-2">
            <span class="t-cartao font-semibold">{c.nome}</span>
            <Badge texto={rotulo(STATUS_CAMPANHA, c.status)} tom={tom(c.status)} />
            {#if c.arquivado_em}<Badge texto="arquivada" />{/if}
            <span class="ml-auto t-legenda text-texto-3">{c.codigo} · criada em {data(c.criado_em)}</span>
          </div>
          <div class="mt-0.5 t-legenda text-texto-2">
            {c.filtros.ufs.join(', ')} · {c.servico_nome ?? c.oferta} · {c.canais.map((k) => CANAIS[k]).join(', ')}
          </div>
          <div class="mt-2.5 flex h-2 overflow-hidden rounded-full bg-borda" title="Andamento dos leads">
            <div class="bg-ok" style="width: {pct(c, c.numeros.convertido)}%"></div>
            <div class="bg-alerta" style="width: {pct(c, c.numeros.contatado)}%"></div>
            <div class="bg-acento" style="width: {pct(c, c.numeros.aprovado + c.numeros.mensagens)}%"></div>
            <div class="bg-acento/40" style="width: {pct(c, c.numeros.pesquisado)}%"></div>
          </div>
          <div class="mt-1.5 flex flex-wrap gap-x-4 t-legenda text-texto-2">
            <span><b class="text-texto">{inteiro(c.numeros.total)}</b> leads</span>
            <span>{inteiro(c.numeros.novo + c.numeros.pesquisando)} na fila</span>
            <span>{inteiro(c.numeros.mensagens)} mensagens prontas</span>
            <span>{inteiro(c.numeros.aprovado)} aprovados</span>
            <span>{inteiro(c.numeros.contatado)} contatados</span>
            <span class="text-ok">{inteiro(c.numeros.convertido)} convertidos</span>
            {#if c.numeros.nota_media !== null}<span>nota média {Math.round(c.numeros.nota_media)}</span>{/if}
          </div>
        </button>
      {/each}
    </div>
  {/if}
</MoldeLista>
