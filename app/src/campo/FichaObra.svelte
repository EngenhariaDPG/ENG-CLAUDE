<script lang="ts">
  // A ficha da obra no celular (fase 15, F15-R03): os dados, o ponto do GPS com "Abrir no mapa" e os equipamentos que
  // estão nela. "Corrigir" abre o cadastro da obra (com o GPS).
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import { toast } from '$lib/toast.svelte';
  import { abrirMapa } from './gps';
  import { textoDoErro } from './nativo';
  import { visao } from './nucleo.svelte';
  import { ir } from './navegacao.svelte';

  let { id }: { id: number } = $props();
  const v = $derived(visao());
  const o = $derived(v.obras.find((x) => x.id === id));
  const equipamentos = $derived(v.equipamentos.filter((e) => e.resumo.obra_id === id));

  async function mapa() {
    if (!o || o.dados.latitude == null || o.dados.longitude == null) return;
    try {
      await abrirMapa({ latitude: o.dados.latitude, longitude: o.dados.longitude });
    } catch (e) {
      toast.erro(textoDoErro(e));
    }
  }
</script>

{#if o}
  {@const d = o.dados}
  <section class="space-y-3" data-ficha-obra={id}>
    <div class="flex items-start justify-between gap-2">
      <div>
        <h1 class="t-pagina font-semibold">{d.nome}</h1>
        {#if v.obrasPendentes.has(id)}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA.amarelo}">com mudança para o ERP</span>{/if}
      </div>
      <button class="btn min-h-11" onclick={() => ir({ nome: 'obra-form', id })} data-corrigir-obra>Corrigir</button>
    </div>
    <dl class="t-cartao grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 t-texto">
      <dt class="text-texto-3">Endereço</dt><dd data-obra-endereco>{d.endereco ?? '—'}</dd>
      <dt class="text-texto-3">Cidade</dt><dd>{d.cidade ? `${d.cidade}${d.uf ? `/${d.uf}` : ''}` : '—'}</dd>
      <dt class="text-texto-3">Construtora</dt><dd>{d.construtora ?? '—'}</dd>
      <dt class="text-texto-3">Contato</dt>
      <dd>{d.contato_nome ?? '—'}{#if d.contato_telefone} · <a class="text-acento" href="tel:{d.contato_telefone}">{d.contato_telefone}</a>{/if}</dd>
      {#if d.cno}<dt class="text-texto-3">CNO</dt><dd>{d.cno}</dd>{/if}
    </dl>
    {#if d.latitude != null && d.longitude != null}
      <button class="btn min-h-11 w-full justify-center" onclick={mapa} data-abrir-mapa>Abrir no mapa</button>
    {:else}
      <p class="t-legenda text-texto-3">Sem o ponto do GPS: em "Corrigir", use "Usar a minha localização" no canteiro.</p>
    {/if}

    <h2 class="pt-1 font-semibold">Equipamentos na obra ({equipamentos.length})</h2>
    {#each equipamentos as e (e.resumo.id)}
      <button class="t-cartao block w-full text-left" onclick={() => ir({ nome: 'equipamento', id: e.resumo.id })} data-obra-equipamento={e.resumo.id}>
        <span class="block font-medium">{e.resumo.identificacao}</span>
        <span class="block t-legenda text-texto-3">{e.resumo.parceiro_nome}</span>
      </button>
    {/each}
    {#if !equipamentos.length}<p class="t-legenda text-texto-3">Nenhum equipamento nesta obra agora.</p>{/if}
  </section>
{:else}
  <p class="t-legenda text-texto-3">Obra fora da cópia do celular.</p>
{/if}
