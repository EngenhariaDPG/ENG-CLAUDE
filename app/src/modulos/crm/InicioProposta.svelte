<script lang="ts">
  // Checklist de início (ADR 0034): depois do aceite, o que falta para começar — sinal, dados da
  // nota, ART, data de início. A agenda lembra enquanto houver passo aberto, com a mensagem pronta
  // para pedir ao cliente o que depende dele.
  import { executar } from '$lib/api';
  import type { PassoInicio, PropostaCompleta } from '$lib/tipos';
  import Icone from '$lib/ui/Icone.svelte';

  let { pc, onsalvo }: { pc: PropostaCompleta; onsalvo: (r: PropostaCompleta) => void } = $props();

  let passos = $state<PassoInicio[]>([]);
  let sujo = $state(false);
  let novo = $state('');
  $effect(() => {
    passos = structuredClone($state.snapshot(pc.inicio ?? []));
    sujo = false;
  });
  const feitos = $derived(passos.filter((p) => p.feito).length);

  async function salvar() {
    const r = await executar('proposta_inicio_salvar', { id: pc.proposta.id, passos }, 'Checklist salvo');
    if (r) onsalvo(r);
  }
  function acrescentar() {
    if (!novo.trim()) return;
    passos = [...passos, { item: novo.trim(), feito: false, obs: null, para_cliente: null }];
    novo = '';
    sujo = true;
  }
</script>

<section class="card">
  <div class="card-titulo">
    <span>Para começar <span class="font-normal text-texto-3">{feitos}/{passos.length}{feitos === passos.length && passos.length ? ' — tudo pronto' : ''}</span></span>
    {#if sujo}<button class="btn btn-primario btn-sm" onclick={salvar}>Salvar</button>{/if}
  </div>
  {#if !pc.proposta.inicio}
    <p class="px-4 pt-2 text-[12px] text-texto-3">Proposta aceita antes da 2.31: estes são os passos padrão. Salve para a agenda acompanhar.</p>
  {/if}
  <ul class="flex flex-col gap-1 px-4 py-3">
    {#each passos as p, i (i)}
      <li class="flex items-center gap-2 text-[13px]">
        <input type="checkbox" class="accent-[var(--acento)]" bind:checked={p.feito} onchange={() => (sujo = true)} aria-label={p.item} />
        <span class="w-80 shrink-0 {p.feito ? 'text-texto-3 line-through' : ''}">{p.item}{#if p.para_cliente}<span class="ml-1 text-[11px] text-texto-3" title="Entra na mensagem ao cliente">· cliente</span>{/if}</span>
        <input class="input h-7" value={p.obs ?? ''} oninput={(e) => { p.obs = e.currentTarget.value || null; sujo = true; }} placeholder="nº da ART, data combinada, observação" />
      </li>
    {/each}
  </ul>
  <div class="flex gap-2 border-t border-borda px-4 py-2">
    <input class="input h-7" bind:value={novo} placeholder="Acrescentar passo (contrato, integração de segurança…)" onkeydown={(e) => { if (e.key === 'Enter') acrescentar(); }} />
    <button class="btn btn-sm" onclick={acrescentar}><Icone nome="mais" tamanho={13} />Acrescentar</button>
  </div>
</section>
