<script lang="ts">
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
  import StatusFila from '../StatusFila.svelte';

  let lista = $state<Campanha[] | null>(null);
  let arquivadas = $state(false);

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

  function pct(c: Campanha, n: number) {
    return c.numeros.total ? (n / c.numeros.total) * 100 : 0;
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4 flex items-end justify-between gap-4">
    <div>
      <h1 class="titulo-pagina">Campanhas</h1>
      <p class="sub">Encontre empresas de um setor numa região, deixe a IA pesquisar cada uma e escrever o primeiro contato.</p>
    </div>
    <button class="btn btn-primario" onclick={() => ir('/campanhas/nova')}><Icone nome="mais" tamanho={14} />Nova campanha</button>
  </div>

  <div class="mb-4"><StatusFila onmudou={carregar} /></div>

  {#if !lista}
    <Carregando />
  {:else if !lista.length}
    <div class="card">
      <Vazio titulo="Nenhuma campanha ainda" texto="Escolha estados, cidades e atividades (CNAE); o Eng monta a lista de empresas pela base da Receita e a IA prepara cada abordagem." />
      <div class="pb-6 text-center"><button class="btn btn-primario" onclick={() => ir('/campanhas/nova')}>Criar a primeira campanha</button></div>
    </div>
  {:else}
    <div class="grid gap-3">
      {#each lista as c (c.id)}
        <button class="card px-4 py-3 text-left transition-colors hover:border-acento/40" onclick={() => ir(`/campanhas/${c.id}`)}>
          <div class="flex flex-wrap items-center gap-2">
            <span class="text-[15px] font-semibold">{c.nome}</span>
            <Badge texto={rotulo(STATUS_CAMPANHA, c.status)} tom={tom(c.status)} />
            {#if c.arquivado_em}<Badge texto="arquivada" />{/if}
            <span class="ml-auto text-[11px] text-texto-3">{c.codigo} · criada em {data(c.criado_em)}</span>
          </div>
          <div class="mt-0.5 text-[12px] text-texto-2">
            {c.filtros.ufs.join(', ')} · {c.servico_nome ?? c.oferta} · {c.canais.map((k) => CANAIS[k]).join(', ')}
          </div>
          <div class="mt-2.5 flex h-2 overflow-hidden rounded-full bg-borda" title="Andamento dos leads">
            <div class="bg-ok" style="width: {pct(c, c.numeros.convertido)}%"></div>
            <div class="bg-alerta" style="width: {pct(c, c.numeros.contatado)}%"></div>
            <div class="bg-acento" style="width: {pct(c, c.numeros.aprovado + c.numeros.mensagens)}%"></div>
            <div class="bg-acento/40" style="width: {pct(c, c.numeros.pesquisado)}%"></div>
          </div>
          <div class="mt-1.5 flex flex-wrap gap-x-4 text-[12px] text-texto-2">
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
  <label class="mt-4 flex items-center gap-2 text-[12px] text-texto-2"><input type="checkbox" bind:checked={arquivadas} onchange={carregar} /> Mostrar arquivadas</label>
</div>
