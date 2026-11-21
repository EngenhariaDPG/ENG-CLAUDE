<script lang="ts">
  // Passo "Catálogo" do assistente da primeira abertura (F7-R05): o catálogo a partir dos modelos
  // prontos. Marque os serviços que a empresa vende; cada um entra no catálogo como o modelo é (dá
  // para ajustar o preço e a composição depois, no Catálogo). Os que já existem com o mesmo nome não
  // entram de novo.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { DadosServico } from '../../gerado/api';
  import Carregando from '$lib/ui/Carregando.svelte';

  let modelos = $state<DadosServico[] | null>(null);
  let jaTem = $state<string[]>([]);
  let marcados = $state<string[]>([]);

  onMount(async () => {
    try {
      const [m, atuais] = await Promise.all([chamar('servico_modelos'), chamar('servico_listar', { busca: '', arquivados: false })]);
      jaTem = atuais.map((s) => s.nome.toLowerCase());
      modelos = m;
    } catch (e) {
      tratarErro(e);
    }
  });

  /** Cria no catálogo os modelos marcados; nada marcado é pular (o catálogo fica como está). */
  export async function salvar(): Promise<boolean> {
    try {
      for (const m of (modelos ?? []).filter((x) => marcados.includes(x.nome) && !jaTem.includes(x.nome.toLowerCase()))) {
        await chamar('servico_salvar', { dados: m });
      }
      return true;
    } catch (e) {
      tratarErro(e);
      return false;
    }
  }
</script>

{#if !modelos}
  <Carregando />
{:else}
  <div class="card divide-y divide-borda" data-modelos>
    {#each modelos as m (m.nome)}
      {@const existe = jaTem.includes(m.nome.toLowerCase())}
      <label class="flex items-start gap-3 px-4 py-2.5 {existe ? 'opacity-60' : 'cursor-pointer hover:bg-superficie-2'}">
        <input type="checkbox" class="mt-1" value={m.nome} bind:group={marcados} disabled={existe} />
        <span class="min-w-0 flex-1">
          <span class="block t-texto font-medium">{m.nome}{existe ? ' (já está no catálogo)' : ''}</span>
          <span class="block t-legenda text-texto-2">{m.descricao}</span>
        </span>
      </label>
    {/each}
  </div>
  <p class="mt-2 t-legenda text-texto-3">{marcados.length ? `${marcados.length} marcado(s)` : 'Nenhum marcado: o catálogo fica como está.'}</p>
{/if}
