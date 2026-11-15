<script lang="ts">
  // Cartão do painel: as melhores oportunidades novas do Raio-X (notícias + catálogo + clientes e leads).
  import { onMount } from 'svelte';
  import { chamar, executar } from '$lib/api';
  import { relativo } from '$lib/formato';
  import type { ResumoRadar, SugestaoRadar } from '$lib/tipos';
  import CartaoSugestao from './CartaoSugestao.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let lista = $state<SugestaoRadar[] | null>(null);
  let ultima = $state<string | null>(null);
  let rodando = $state(false);

  async function carregar() {
    try {
      const [l, c] = await Promise.all([
        chamar('radar_listar', { situacao: 'nova', limite: 5 }),
        chamar('radar_configuracao', {}),
      ]);
      lista = l;
      ultima = c.ultima_rodada;
    } catch {
      // sem o módulo comercial (ou sem permissão): o cartão simplesmente não aparece
      lista = null;
    }
  }
  onMount(carregar);

  async function atualizar() {
    rodando = true;
    const r = await executar('radar_atualizar', {});
    rodando = false;
    if (r) await carregar();
  }
</script>

{#if lista}
  <section class="card mb-4">
    <div class="card-titulo">
      <span class="flex items-center gap-2"><Icone nome="raio" tamanho={14} />Raio-X de oportunidades</span>
      <span class="flex items-center gap-3 text-xs font-normal">
        <span class="text-texto-3">{ultima ? `notícias lidas ${relativo(ultima)}` : 'ainda não rodou'}</span>
        <button class="link" disabled={rodando} onclick={atualizar}>{rodando ? 'Lendo notícias…' : 'Atualizar'}</button>
        <a class="link" href="#/radar">ver tudo</a>
      </span>
    </div>
    {#if !lista.length}
      <p class="px-4 py-5 text-[13px] text-texto-3">
        {ultima ? 'Nenhuma oportunidade nova agora. O Eng lê as notícias a cada 6 horas e cruza com seu catálogo, clientes e leads.' : 'Clique em Atualizar para o Eng ler as notícias e cruzar com seu catálogo, clientes e leads.'}
      </p>
    {:else}
      <div class="divide-y divide-borda">
        {#each lista as s (s.id)}<CartaoSugestao {s} compacto onmudou={carregar} />{/each}
      </div>
    {/if}
  </section>
{/if}
