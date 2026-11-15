<script lang="ts">
  // Cadência de toques da campanha (ADR 0035): depois do primeiro contato, em que dia e por qual
  // canal vem cada toque. A agenda puxa o toque do dia até o lead responder.
  import { executar } from '$lib/api';
  import type { Canal, PassoCadencia } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';

  let { campanhaId, cadencia, onsalvo }: { campanhaId: number; cadencia: PassoCadencia[]; onsalvo: () => void } = $props();

  const NOMES: Record<string, string> = { email: 'E-mail', whatsapp: 'WhatsApp', ligacao: 'Ligação' };
  let editando = $state(false);
  let passos = $state<PassoCadencia[]>([]);
  function editar() {
    passos = cadencia.map((p) => ({ ...p }));
    editando = true;
  }
  function acrescentar() {
    const ultimo = passos.length ? passos[passos.length - 1].dia : 0;
    passos = [...passos, { dia: Math.min(ultimo + 4, 90), canal: 'email' as Canal }];
  }
  async function salvar() {
    const r = await executar('campanha_cadencia_salvar', { id: campanhaId, passos: passos.map((p) => ({ dia: Number(p.dia), canal: p.canal })) }, 'Cadência salva');
    if (r) {
      editando = false;
      onsalvo();
    }
  }
</script>

<section class="card mb-4">
  <div class="flex flex-wrap items-center gap-2 px-4 py-3 text-[13px]">
    <span class="font-medium">Cadência</span>
    {#if !editando}
      <span class="rounded-full border border-borda px-2 py-0.5 text-[12px]">Dia 0 · primeiro contato</span>
      {#each cadencia as p, i (i)}
        <span class="text-texto-3">→</span>
        <span class="rounded-full border border-borda px-2 py-0.5 text-[12px]">Dia {p.dia} · {NOMES[p.canal] ?? p.canal}</span>
      {:else}
        <span class="text-texto-3">sem toques depois do primeiro contato</span>
      {/each}
      <span class="text-[12px] text-texto-3">· para quando o lead responde</span>
      <button class="btn btn-sm ml-auto" onclick={editar}><Icone nome="editar" tamanho={13} />Editar</button>
    {:else}
      <span class="text-[12px] text-texto-3">dias depois do primeiro contato (até seis toques, até o dia 90)</span>
    {/if}
  </div>
  {#if editando}
    <div class="flex flex-col gap-2 border-t border-borda px-4 py-3">
      {#each passos as p, i (i)}
        <div class="flex items-center gap-2 text-[13px]">
          <span class="w-14 text-texto-3">{i + 1}º toque</span>
          <span>dia</span><input class="input h-7 w-20" type="number" min="1" max="90" bind:value={p.dia} />
          <select class="input h-7 w-40" bind:value={p.canal}>
            <option value="whatsapp">WhatsApp</option><option value="ligacao">Ligação (roteiro)</option><option value="email">E-mail</option>
          </select>
          <button class="btn btn-fantasma btn-sm text-perigo" aria-label="Tirar o toque" onclick={() => (passos = passos.filter((_, k) => k !== i))}><Icone nome="lixo" tamanho={13} /></button>
        </div>
      {/each}
      <div class="flex gap-2">
        {#if passos.length < 6}<button class="btn btn-sm" onclick={acrescentar}><Icone nome="mais" tamanho={13} />Acrescentar toque</button>{/if}
        <button class="btn btn-sm btn-fantasma" onclick={() => (passos = [{ dia: 3, canal: 'whatsapp' }, { dia: 7, canal: 'ligacao' }, { dia: 14, canal: 'email' }])}>Voltar ao padrão</button>
        <span class="ml-auto flex gap-2">
          <button class="btn btn-sm" onclick={() => (editando = false)}>Cancelar</button>
          <button class="btn btn-sm btn-primario" onclick={salvar}>Salvar</button>
        </span>
      </div>
    </div>
  {/if}
</section>
