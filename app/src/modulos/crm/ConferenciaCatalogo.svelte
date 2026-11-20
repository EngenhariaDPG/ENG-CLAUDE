<script lang="ts">
  // A conferência do catálogo (2.44, F5-R01, docs/acabamento/fase-5.md): com o Eng ERP dono do
  // catálogo, os serviços do CRM de mesmo nome que um do ERP aparecem em pares. O Denys confirma cada
  // par; o serviço do CRM fica arquivado, ligado ao do ERP (nada é apagado; as oportunidades antigas
  // continuam apontando para ele). Os serviços do CRM sem par aparecem para saber.
  import { executar } from '$lib/api';
  import type { ConferenciaCatalogo, ParDoCatalogo } from '$lib/gerado/api';
  import { moeda } from '$lib/formato';
  import Confirmar from '$lib/ui/Confirmar.svelte';

  let { conf = $bindable() }: { conf: ConferenciaCatalogo } = $props();
  let par = $state<ParDoCatalogo | null>(null);
  let confirmar = $state(false);

  function pedir(p: ParDoCatalogo) {
    par = p;
    confirmar = true;
  }
  async function juntar() {
    if (!par) return;
    const r = await executar('catalogo_juntar', { crm: par.crm.id, erp: par.erp.id }, 'Serviços juntados');
    if (r) conf = r;
    par = null;
  }
</script>

{#if conf.pares.length || conf.sem_par.length}
  <section class="card mb-4" data-conferencia>
    <div class="card-titulo">Juntar os dois catálogos <span class="font-normal text-texto-3">{conf.pares.length} par(es) para confirmar</span></div>
    {#if conf.pares.length}
      <table class="tabela">
        <thead><tr><th>Serviço do CRM</th><th>Serviço do Eng ERP</th><th></th></tr></thead>
        <tbody>
          {#each conf.pares as p (p.crm.id)}
            <tr>
              <td>{p.crm.nome} <span class="text-[11px] text-texto-3">{moeda(p.crm.preco_base)}</span></td>
              <td><span class="font-mono text-[11px] text-texto-3">{p.erp.codigo_erp}</span> {p.erp.nome} <span class="text-[11px] text-texto-3">{moeda(p.erp.preco_base)}</span></td>
              <td class="text-right"><button class="btn btn-sm" onclick={() => pedir(p)}>Juntar</button></td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
    {#if conf.sem_par.length}
      <p class="border-t border-borda px-4 py-2 text-[12px] text-texto-2" data-sem-par>
        Sem par no Eng ERP: {conf.sem_par.map((s) => s.nome).join(', ')}. Eles continuam nas oportunidades antigas; para vender de novo, cadastre no Eng ERP.
      </p>
    {/if}
  </section>
{/if}

<Confirmar bind:aberto={confirmar} titulo="Juntar os serviços?"
  texto={par ? `"${par.crm.nome}" do CRM fica arquivado, ligado a "${par.erp.nome}" do Eng ERP. Nada é apagado: as oportunidades antigas continuam com ele.` : ''}
  rotulo="Juntar" onconfirmar={juntar} />
