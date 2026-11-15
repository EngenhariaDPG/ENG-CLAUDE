<script lang="ts">
  // A persona da campanha (ADR 0038): para quem as mensagens da IA e o roteiro de ligação falam.
  import { chamar, executar, tratarErro } from '$lib/api';
  import type { Persona } from '$lib/tipos';

  let { campanhaId, personaId, personaNome, onsalvo }: { campanhaId: number; personaId: number | null; personaNome: string | null; onsalvo: () => void } = $props();

  let editando = $state(false);
  let personas = $state<Persona[]>([]);
  let escolhida = $state<number | ''>('');
  async function editar() {
    try {
      personas = await chamar('persona_listar', {});
      escolhida = personaId ?? '';
      editando = true;
    } catch (e) {
      tratarErro(e);
    }
  }
  async function salvar() {
    const r = await executar('campanha_persona', { id: campanhaId, persona_id: escolhida === '' ? null : Number(escolhida) }, 'Persona da campanha salva');
    if (r) {
      editando = false;
      onsalvo();
    }
  }
</script>

<section class="card mb-4">
  <div class="flex flex-wrap items-center gap-2 px-4 py-3 text-[13px]">
    <span class="font-medium">Persona</span>
    {#if !editando}
      {#if personaNome}
        <a class="rounded-full border border-borda px-2 py-0.5 text-[12px] hover:border-acento" href="#/personas">{personaNome}</a>
        <span class="text-[12px] text-texto-3">· a IA escreve para ela e o roteiro usa as dores e objeções</span>
      {:else}
        <span class="text-texto-3">nenhuma — as mensagens saem só pela pesquisa da empresa</span>
      {/if}
      <button class="btn btn-sm ml-auto" onclick={editar}>{personaNome ? 'Trocar' : 'Escolher'}</button>
    {:else}
      <select class="input h-7 w-80" bind:value={escolhida}>
        <option value="">Sem persona</option>
        {#each personas as p (p.id)}<option value={p.id}>{p.nome}</option>{/each}
      </select>
      <a class="link text-[12px]" href="#/personas?novo=1">nova persona</a>
      <span class="ml-auto flex gap-2">
        <button class="btn btn-sm" onclick={() => (editando = false)}>Cancelar</button>
        <button class="btn btn-sm btn-primario" onclick={salvar}>Salvar</button>
      </span>
    {/if}
  </div>
</section>
