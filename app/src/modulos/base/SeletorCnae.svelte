<script lang="ts">
  // Escolhe CNAEs da tabela oficial do IBGE: digite atividade ("padaria") ou código ("4120", "4120-4/00").
  import { chamar } from '$lib/api';
  import type { CnaeOficial } from '$lib/tipos';
  import { formatarCnae } from '$lib/formato';
  import Icone from '$lib/ui/Icone.svelte';

  let { cnaes = $bindable<CnaeOficial[]>([]) }: { cnaes?: CnaeOficial[] } = $props();

  let busca = $state('');
  let opcoes = $state<CnaeOficial[]>([]);
  let buscando = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function procurar() {
    clearTimeout(timer);
    const t = busca.trim();
    if (t.length < 2) {
      opcoes = [];
      return;
    }
    timer = setTimeout(async () => {
      buscando = true;
      try {
        opcoes = await chamar('cnae_buscar', { texto: t });
      } catch {
        opcoes = [];
      } finally {
        buscando = false;
      }
    }, 200);
  }
  function escolher(c: CnaeOficial) {
    if (!cnaes.some((x) => x.codigo === c.codigo)) cnaes = [...cnaes, c];
    busca = '';
    opcoes = [];
  }
  const naoAchou = $derived(busca.trim().length >= 2 && !buscando && opcoes.length === 0);
</script>

<div class="relative">
  <input class="input" placeholder="Atividade ou código: padaria, usinagem, 4120, 2539-0/01…" bind:value={busca} oninput={procurar}
    onkeydown={(e) => { if (e.key === 'Enter') e.preventDefault(); }}
    onblur={() => setTimeout(() => (opcoes = []), 150)} />
  {#if opcoes.length}
    <div class="absolute z-20 mt-1 max-h-72 w-full overflow-y-auto rounded-[2px] border border-borda bg-superficie shadow-lg">
      {#each opcoes as o (o.codigo)}
        <button type="button" class="flex w-full gap-2 px-3 py-1.5 text-left text-[13px] hover:bg-superficie-2 {cnaes.some((x) => x.codigo === o.codigo) ? 'opacity-50' : ''}"
          onmousedown={(e) => { e.preventDefault(); escolher(o); }}>
          <span class="shrink-0 font-mono text-[11px] text-texto-3">{formatarCnae(o.codigo)}</span>
          <span>{o.descricao}<span class="block text-[11px] text-texto-3">{o.classe_descricao}</span></span>
        </button>
      {/each}
    </div>
  {/if}
</div>
{#if naoAchou}<p class="mt-1 text-[11px] text-alerta">Nada na tabela oficial com “{busca}”. Tente outra palavra (ex.: “fabricação”, “comércio”, “instalação”).</p>{/if}
{#if cnaes.length}
  <div class="mt-2 flex flex-wrap gap-1.5">
    {#each cnaes as c (c.codigo)}
      <span class="inline-flex items-center gap-1 rounded-full border border-acento/30 bg-acento-suave px-2 py-0.5 text-[12px]">
        <span class="font-mono text-[10px] text-texto-3">{formatarCnae(c.codigo)}</span>{c.descricao}
        <button type="button" aria-label="Remover" onclick={() => (cnaes = cnaes.filter((x) => x.codigo !== c.codigo))}><Icone nome="x" tamanho={12} /></button>
      </span>
    {/each}
  </div>
{/if}
