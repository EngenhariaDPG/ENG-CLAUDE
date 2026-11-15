<script lang="ts">
  // Cidade da tabela oficial do IBGE (o Eng recusa cidade digitada que não existe).
  import { chamar } from '$lib/api';
  import type { MunicipioOficial } from '$lib/tipos';

  let {
    cidade = $bindable<string>(''),
    uf = $bindable<string>(''),
    erro = false,
  }: { cidade?: string; uf?: string; erro?: boolean } = $props();

  const UFS = ['AC','AL','AP','AM','BA','CE','DF','ES','GO','MA','MT','MS','MG','PA','PB','PR','PE','PI','RJ','RN','RS','RO','RR','SC','SP','SE','TO'];
  let opcoes = $state<MunicipioOficial[]>([]);
  let confirmada = $state(true);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function procurar() {
    confirmada = false;
    clearTimeout(timer);
    const t = cidade.trim();
    if (t.length < 2) {
      opcoes = [];
      return;
    }
    timer = setTimeout(async () => {
      try {
        opcoes = await chamar('municipio_buscar', { texto: t, uf: uf || null });
      } catch {
        opcoes = [];
      }
    }, 150);
  }
  function escolher(m: MunicipioOficial) {
    cidade = m.nome;
    uf = m.uf;
    opcoes = [];
    confirmada = true;
  }
</script>

<div class="flex gap-1">
  <div class="relative flex-1">
    <input class="input {erro ? 'input-erro' : ''}" placeholder="Digite e escolha a cidade" bind:value={cidade} oninput={procurar}
      onblur={() => setTimeout(() => (opcoes = []), 150)} />
    {#if opcoes.length}
      <div class="absolute z-20 mt-1 max-h-64 w-full overflow-y-auto rounded-[2px] border border-borda bg-superficie shadow-lg">
        {#each opcoes as m (m.codigo_ibge)}
          <button type="button" class="flex w-full justify-between gap-2 px-3 py-1.5 text-left text-[13px] hover:bg-superficie-2"
            onmousedown={(e) => { e.preventDefault(); escolher(m); }}>
            <span>{m.nome}</span><span class="text-[11px] text-texto-3">{m.uf}{m.ddd ? ` · DDD ${m.ddd}` : ''}</span>
          </button>
        {/each}
      </div>
    {/if}
  </div>
  <select class="input w-20" bind:value={uf} onchange={() => { if (cidade) procurar(); }} aria-label="UF">
    <option value="">UF</option>
    {#each UFS as u (u)}<option>{u}</option>{/each}
  </select>
</div>
{#if !confirmada && cidade.trim().length >= 2 && !opcoes.length}<p class="mt-1 text-[11px] text-alerta">Escolha a cidade na lista (confira a UF).</p>{/if}
