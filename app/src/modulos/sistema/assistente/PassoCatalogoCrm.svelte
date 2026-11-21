<script lang="ts">
  // Passo "Catálogo" do assistente da primeira abertura do Eng CRM (F7-R06). Com o Eng ERP ligado e dono
  // do catálogo (fase 5), o catálogo vem de lá e aqui é só para ler: o passo só mostra. Sem o ERP,
  // cadastre os serviços que o escritório vende com o nome e o preço de referência; o resto (pacotes,
  // checklist, motivos) se completa em Configurações → Catálogo de serviços.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '$lib/api';
  import type { Servico } from '$lib/tipos';
  import { moeda, paraDecimal } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import CampoValor from '$lib/ui/CampoValor.svelte';

  let servicos = $state<Servico[]>([]);
  let doErp = $state(false);
  let nome = $state('');
  let preco = $state<string | null>(null);
  let recorrente = $state(false);

  async function carregar() {
    const [l, c] = await Promise.all([chamar('servico_listar'), chamar('catalogo_conferencia', {})]);
    doErp = c.erp_e_dono;
    servicos = doErp ? l.filter((s) => s.id_erp != null) : l;
  }
  onMount(() => carregar().catch(tratarErro));

  /** Cadastra um serviço com o nome, o preço e se é recorrente. */
  async function adicionar() {
    if (!nome.trim()) return;
    try {
      await chamar('servico_salvar', { dados: { nome: nome.trim(), unidade: recorrente ? 'mês' : 'serviço', preco_base: paraDecimal(preco ?? ''), recorrente } });
      [nome, preco, recorrente] = ['', null, false];
      await carregar();
    } catch (e) {
      tratarErro(e);
    }
  }

  /** Nada a gravar ao seguir: cada serviço foi gravado ao adicionar. */
  export async function salvar(): Promise<boolean> {
    return true;
  }
</script>

{#if doErp}
  <p class="mb-3 rounded-[2px] border border-azul/30 bg-azul-suave px-3 py-2 t-legenda text-azul" data-catalogo-do-erp>
    O catálogo e o preço vêm do Eng ERP: para mudar, edite lá. Aqui ele aparece só para ler.
  </p>
{:else}
  <div class="grid grid-cols-[1fr_160px_auto_auto] items-end gap-3">
    <Campo rotulo="Serviço"><input class="input" bind:value={nome} placeholder="Ex.: PMOC mensal" onkeydown={(e) => e.key === 'Enter' && adicionar()} /></Campo>
    <Campo rotulo="Preço de referência"><CampoValor bind:valor={preco} /></Campo>
    <label class="mb-2 flex items-center gap-2 t-texto"><input type="checkbox" bind:checked={recorrente} /> Recorrente</label>
    <button class="btn" onclick={adicionar} disabled={!nome.trim()}>Adicionar</button>
  </div>
{/if}
<ul class="mt-4 divide-y divide-borda rounded-[2px] border border-borda" data-servicos>
  {#each servicos as s (s.id)}
    <li class="flex justify-between px-4 py-2 t-texto"><span>{s.nome}</span><span class="num text-texto-2">{s.preco_base ? moeda(s.preco_base) : '—'}</span></li>
  {:else}
    <li class="px-4 py-3 t-texto text-texto-3">Nenhum serviço ainda.</li>
  {/each}
</ul>
