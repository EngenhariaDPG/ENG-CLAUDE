<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import type { ModeloTarefa } from '$lib/tipos';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Badge from '$lib/ui/Badge.svelte';

  let modelos = $state<ModeloTarefa[] | null>(null);
  let campos = $state<{ campo: string; descricao: string }[]>([]);
  let sel = $state<string | null>(null);
  let assunto = $state('');
  let texto = $state('');

  async function carregar() {
    try {
      const r = await chamar('mensagem_modelos');
      modelos = r.modelos;
      campos = r.campos;
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  function abrir(m: ModeloTarefa) {
    sel = m.tipo;
    assunto = m.assunto;
    texto = m.texto;
  }
  async function salvar() {
    if (sel && (await executar('mensagem_modelo_salvar', { tipo: sel, assunto, texto }, 'Modelo salvo'))) {
      sel = null;
      carregar();
    }
  }
  async function restaurar(t: string) {
    if (await executar('mensagem_modelo_restaurar', { tipo: t }, 'Modelo padrão restaurado')) {
      sel = null;
      carregar();
    }
  }
</script>

<section class="card mb-4" id="mensagens">
  <div class="card-titulo">Mensagens das tarefas <span class="font-normal text-texto-3">o texto que já vem pronto em cada follow-up, cobrança, renovação…</span></div>
  {#if !modelos}
    <Carregando />
  {:else}
    <ul class="divide-y divide-borda">
      {#each modelos as m (m.tipo)}
        <li class="px-4 py-2 text-[13px]">
          {#if sel === m.tipo}
            <div class="space-y-2">
              <div class="font-medium">{m.rotulo}</div>
              <input class="input" bind:value={assunto} placeholder="Assunto (e-mail)" />
              <textarea class="input font-[inherit]" rows="7" bind:value={texto}></textarea>
              <p class="text-[11px] text-texto-3">Campos: {#each campos as c (c.campo)}<code class="mr-1 rounded bg-superficie-2 px-1" title={c.descricao}>{c.campo}</code>{/each}</p>
              <div class="flex justify-end gap-2">
                <button class="btn" onclick={() => (sel = null)}>Cancelar</button>
                <button class="btn btn-primario" onclick={salvar}>Salvar</button>
              </div>
            </div>
          {:else}
            <div class="flex items-center gap-3">
              <span class="w-48 shrink-0 font-medium">{m.rotulo}</span>
              <span class="min-w-0 flex-1 truncate text-texto-2">{m.texto.split('\n').find((l) => l.trim() && !l.startsWith('Olá')) ?? m.texto}</span>
              {#if m.personalizado}<Badge texto="seu texto" tom="azul" /><button class="btn btn-fantasma btn-sm" onclick={() => restaurar(m.tipo)}>Restaurar</button>{/if}
              <button class="btn btn-sm" onclick={() => abrir(m)}>Editar</button>
            </div>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
</section>
