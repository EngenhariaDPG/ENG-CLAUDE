<script lang="ts">
  // Os contratos ativos do Eng ERP na carteira (2.44, F5-R05, docs/acabamento/fase-5.md): só para ler,
  // cada um com "Abrir no Eng ERP". O ERP manda a lista a cada conversa; com a integração desligada a
  // lista vem vazia e o quadro some (a carteira é só a do CRM, F5-R08).
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '$lib/api';
  import type { ContratoDoErp } from '$lib/gerado/api';
  import { data, moeda } from '$lib/formato';
  import { abrirNoErp } from './erp';

  let { empresaId = null }: { empresaId?: number | null } = $props();
  let lista = $state<ContratoDoErp[]>([]);

  onMount(async () => {
    try {
      lista = await chamar('erp_contratos', { empresa_id: empresaId });
    } catch (e) {
      tratarErro(e);
    }
  });
</script>

{#if lista.length}
  <section class="card mb-4" data-contratos-erp>
    <div class="card-titulo">Contratos no Eng ERP <span class="font-normal text-texto-3">{lista.length} ativo(s) · só para ler: o contrato é editado no Eng ERP</span></div>
    <table class="tabela">
      <thead><tr><th>Contrato</th>{#if !empresaId}<th>Cliente</th>{/if}<th>Objeto</th><th>Vigência</th><th class="text-right">Mensal</th><th></th></tr></thead>
      <tbody>
        {#each lista as c (c.id_erp)}
          <tr>
            <td class="font-medium whitespace-nowrap">{c.numero}</td>
            {#if !empresaId}<td>{#if c.empresa_id}<a class="link" href="#/empresas/{c.empresa_id}">{c.empresa_nome}</a>{:else}<span class="text-texto-3">não cadastrada aqui</span>{/if}</td>{/if}
            <td class="max-w-80 truncate">{c.descricao ?? ''}</td>
            <td class="whitespace-nowrap">{data(c.inicio)} a {data(c.fim)}</td>
            <td class="num">{c.valor_mensal ? moeda(c.valor_mensal) : '—'}</td>
            <td class="text-right"><button class="btn btn-sm" onclick={() => abrirNoErp(`/contratos/${c.id_erp}`)}>Abrir no Eng ERP</button></td>
          </tr>
        {/each}
      </tbody>
    </table>
  </section>
{/if}
