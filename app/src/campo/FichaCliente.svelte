<script lang="ts">
  // A ficha do cliente no celular (fase 15, F15-R02): os dados, os equipamentos dele e as obras onde eles estão.
  // "Corrigir" abre o cadastro; a correção vai ao ERP como mudança do celular.
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import { visao } from './nucleo.svelte';
  import { ir } from './navegacao.svelte';
  import { cnpjComMascara } from './texto';

  let { id }: { id: number } = $props();
  const v = $derived(visao());
  const c = $derived(v.clientes.find((x) => x.id === id));
  const equipamentos = $derived(v.equipamentos.filter((e) => e.resumo.parceiro_id === id));
  /** as obras onde os equipamentos dele estão agora (sem repetir) */
  const obras = $derived([...new Map(equipamentos.filter((e) => e.resumo.obra_id != null).map((e) => [e.resumo.obra_id!, e.resumo.obra_nome ?? 'obra'])).entries()]);
</script>

{#if c}
  <section class="space-y-3" data-ficha-cliente={id}>
    <div class="flex items-start justify-between gap-2">
      <div>
        <h1 class="t-pagina font-semibold">{c.nome}</h1>
        {#if v.clientesPendentes.has(id)}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA.amarelo}">com mudança para o ERP</span>{/if}
      </div>
      <button class="btn min-h-11" onclick={() => ir({ nome: 'cliente-form', id })} data-corrigir-cliente>Corrigir</button>
    </div>
    <dl class="t-cartao grid grid-cols-[auto_1fr] gap-x-3 gap-y-1 t-texto">
      <dt class="text-texto-3">CNPJ</dt><dd data-cliente-cnpj>{c.cnpj ? cnpjComMascara(c.cnpj) : '—'}</dd>
      <dt class="text-texto-3">Telefone</dt><dd>{#if c.telefone}<a class="text-acento" href="tel:{c.telefone}">{c.telefone}</a>{:else}—{/if}</dd>
      <dt class="text-texto-3">E-mail</dt><dd class="break-all">{#if c.email}<a class="text-acento" href="mailto:{c.email}">{c.email}</a>{:else}—{/if}</dd>
      <dt class="text-texto-3">Cidade</dt><dd>{c.cidade ? `${c.cidade}${c.uf ? `/${c.uf}` : ''}` : '—'}</dd>
    </dl>

    <h2 class="pt-1 font-semibold">Equipamentos ({equipamentos.length})</h2>
    {#each equipamentos as e (e.resumo.id)}
      <button class="t-cartao block w-full text-left" onclick={() => ir({ nome: 'equipamento', id: e.resumo.id })} data-cliente-equipamento={e.resumo.id}>
        <span class="block font-medium">{e.resumo.identificacao}</span>
        <span class="block t-legenda text-texto-3">{e.obra ? e.obra.nome : 'Fora de obra'}</span>
      </button>
    {/each}
    {#if !equipamentos.length}<p class="t-legenda text-texto-3">Nenhum equipamento deste cliente.</p>{/if}

    {#if obras.length}
      <h2 class="pt-1 font-semibold">Obras</h2>
      {#each obras as [obraId, nome] (obraId)}
        <button class="t-cartao block w-full text-left" onclick={() => ir({ nome: 'obra', id: obraId })}>{nome}</button>
      {/each}
    {/if}
  </section>
{:else}
  <p class="t-legenda text-texto-3">Cliente fora da cópia do celular.</p>
{/if}
