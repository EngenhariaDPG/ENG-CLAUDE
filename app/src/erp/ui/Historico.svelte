<script lang="ts">
  // O histórico da ficha (F3-R03, ADR 0049): as últimas 10 mudanças da coisa, lidas da auditoria
  // (`auditoria_de`): quando, o que mudou e quem fez. Recarrega quando `versao` muda (a ficha passa um
  // número que sobe a cada gravação).
  import { chamar, tratarErro } from '../api';
  import type { MudancaFicha } from '../gerado/api';
  import { data as dataBr } from '$lib/formato';

  let { entidade, id, versao = 0 }: { entidade: string; id: number; versao?: number } = $props();
  let lista = $state<MudancaFicha[] | null>(null);

  $effect(() => {
    const [e, i] = [entidade, id];
    void versao;
    chamar('auditoria_de', { entidade: e, id: i }).then((l) => (lista = l), tratarErro);
  });
  const hora = (q: string) => q.slice(11, 16);
</script>

<section class="card" data-historico>
  <div class="card-titulo">Histórico</div>
  {#if lista && lista.length}
    <ol class="divide-y divide-borda">
      {#each lista as m, i (i)}
        <li class="px-4 py-2">
          <div class="text-[13px] first-letter:uppercase">{m.frase}</div>
          <div class="text-[11px] text-texto-3">{dataBr(m.quando.slice(0, 10))} {hora(m.quando)} · {m.quem}</div>
        </li>
      {/each}
    </ol>
  {:else if lista}
    <p class="px-4 py-3 text-[12px] text-texto-3">Nada gravado ainda.</p>
  {/if}
</section>
