<script lang="ts">
  // [F10-R05, F27-R06] O público pelas bases públicas importadas: "está na base" (qualquer uma das marcadas) e "não
  // está na base" (nenhuma das marcadas; ex.: tirar quem tem dívida ativa). Compara pela raiz do CNPJ com as bases
  // guardadas no computador. Base ainda não importada aparece desligada, com o aviso.
  import { onMount } from 'svelte';
  import { chamar } from '$lib/api';
  import { BASES_FILTRO, alternarBase } from './perfil';

  let { bases = $bindable([]), fora = $bindable([]) }: { bases: string[]; fora: string[] } = $props();

  // as bases importadas (a CNO conta como importada quando há obras: ela vem de Obras do CNO)
  let importadas = $state<Set<string> | null>(null);
  onMount(async () => {
    try {
      const s = await chamar('bases_status');
      importadas = new Set([...s.bases.filter((b) => b.registros > 0).map((b) => b.fonte), 'cno']);
    } catch {
      importadas = null; // sem a situação, nenhuma fica desligada
    }
  });
  const pode = (k: string) => !importadas || importadas.has(k) || bases.includes(k) || fora.includes(k);
</script>

<div class="mt-3 grid gap-4 sm:grid-cols-2" data-filtro-bases>
  <div>
    <div class="rotulo">Está na base <span class="font-normal text-texto-3">(qualquer uma; vazio = todas)</span></div>
    <div class="mt-1 grid gap-1.5 t-texto">
      {#each BASES_FILTRO as [k, v] (k)}
        <label class="flex items-center gap-2 {pode(k) ? '' : 'text-texto-3'}" title={pode(k) ? '' : 'Base ainda não importada (Configurações › Bases públicas)'}>
          <input type="checkbox" checked={bases.includes(k)} disabled={!pode(k) || fora.includes(k)} data-base-tem={k}
            onchange={() => (bases = alternarBase(bases, k))} /> {v}{pode(k) ? '' : ' (não importada)'}</label>
      {/each}
    </div>
  </div>
  <div>
    <div class="rotulo">Não está na base <span class="font-normal text-texto-3">(tira quem aparece em qualquer uma)</span></div>
    <div class="mt-1 grid gap-1.5 t-texto">
      {#each BASES_FILTRO as [k, v] (k)}
        <label class="flex items-center gap-2 {pode(k) ? '' : 'text-texto-3'}">
          <input type="checkbox" checked={fora.includes(k)} disabled={!pode(k) || bases.includes(k)} data-base-fora={k}
            onchange={() => (fora = alternarBase(fora, k))} /> {v}</label>
      {/each}
    </div>
  </div>
</div>
