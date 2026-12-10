<script lang="ts">
  // A tela inicial do Eng Campo (fase 15, F15-R01): um ícone grande para cada parte, como os aplicativos do celular.
  // Em cada ícone, quantos cadastros há; em "Para enviar", quantos itens esperam o envio ao ERP.
  // Fase 16 (F16-R03): o ícone Modelos (os modelos de checklist, criados e corrigidos no celular).
  import { dataHora } from '$lib/formato';
  import { aEnviar, campo, visao } from './nucleo.svelte';
  import { listarInspecoes } from './inspecoes';
  import { modelosDaLista } from './modelos';
  import { ir, type Tela } from './navegacao.svelte';

  const v = $derived(visao());
  const semComputador = $derived(!campo.pareamento && !!campo.dados);
  const inspecoes = $derived(listarInspecoes(campo.dados, campo.fila, campo.mudancas).length);
  const paraEnviar = $derived(aEnviar());

  /** Os ícones: a tela, o nome, a conta embaixo e o desenho (os caminhos do SVG, em 24×24). */
  const icones = $derived<{ tela: Tela['nome']; nome: string; conta: string; desenho: string[]; destaque?: boolean }[]>([
    { tela: 'equipamentos', nome: 'Equipamentos', conta: `${v.equipamentos.length}`, desenho: ['M4 20V9l8-5 8 5v11', 'M9 20v-6h6v6', 'M4 20h16'] },
    { tela: 'clientes', nome: 'Clientes', conta: `${v.clientes.length}`, desenho: ['M12 12a4 4 0 1 0 0-8 4 4 0 0 0 0 8z', 'M4 21c0-4 3.6-6 8-6s8 2 8 6'] },
    { tela: 'obras', nome: 'Obras', conta: `${v.obras.length}`, desenho: ['M12 21s-7-6.2-7-11.5A7 7 0 0 1 19 9.5C19 14.8 12 21 12 21z', 'M12 12a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z'] },
    { tela: 'inspecoes', nome: 'Inspeções', conta: `${inspecoes}`, desenho: ['M9 4h6v3H9z', 'M7 5H5v16h14V5h-2', 'M8.5 14l2.5 2.5 4.5-5'] },
    { tela: 'modelos', nome: 'Modelos', conta: `${modelosDaLista(campo.dados).length}`, desenho: ['M6 3h9l3 3v15H6z', 'M9 9h6', 'M9 13h6', 'M9 17h4'] },
    { tela: 'fila', nome: 'Para enviar', conta: paraEnviar ? `${paraEnviar} esperando` : 'nada esperando', desenho: ['M12 16V4', 'M7 9l5-5 5 5', 'M4 20h16'], destaque: paraEnviar > 0 },
    { tela: 'ajustes', nome: 'Ajustes', conta: semComputador ? 'sem o computador' : campo.pareamento ? 'pareado' : 'não pareado', desenho: ['M4 7h10', 'M18 7h2', 'M4 17h4', 'M12 17h8', 'M16 5v4', 'M10 15v4'] },
  ]);
</script>

<section class="space-y-4" data-inicio>
  <div>
    <h1 class="t-pagina font-semibold">{campo.dados?.empresa || 'Eng Campo'}</h1>
    {#if semComputador}
      <p class="t-legenda text-texto-3" data-modo-sem-computador>Sem o computador: tudo fica no celular até parear</p>
    {:else if campo.dados}
      <p class="t-legenda text-texto-3">Dados do ERP de {dataHora(campo.dados.gerado_em)}</p>
    {/if}
  </div>
  <div class="grid grid-cols-2 gap-3 min-[420px]:grid-cols-3">
    {#each icones as i (i.tela)}
      <button class="flex min-h-32 flex-col items-center justify-center gap-2 rounded-[6px] border bg-superficie p-3 text-center active:bg-superficie-2
        {i.destaque ? 'border-alerta' : 'border-borda'}" onclick={() => ir({ nome: i.tela } as Tela)} data-icone={i.tela}>
        <span class="flex h-14 w-14 items-center justify-center rounded-full {i.destaque ? 'bg-alerta-suave text-alerta' : 'bg-acento-suave text-acento'}">
          <svg viewBox="0 0 24 24" class="h-7 w-7" fill="none" stroke="currentColor" stroke-width="1.75" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
            {#each i.desenho as d (d)}<path {d} />{/each}
          </svg>
        </span>
        <span class="font-semibold">{i.nome}</span>
        <span class="t-legenda {i.destaque ? 'text-alerta' : 'text-texto-3'}">{i.conta}</span>
      </button>
    {/each}
  </div>
</section>
