<script lang="ts">
  // A tela inicial do Eng Campo (fase 15, F15-R01): um ícone grande para cada parte, como os aplicativos do celular.
  // Em cada ícone, quantos cadastros há; em "Para enviar", quantos itens esperam o envio ao ERP.
  // Fase 16 (F16-R03): o ícone Modelos (os modelos de checklist, criados e corrigidos no celular).
  import { dataHora } from '$lib/formato';
  import { aEnviar, campo, visao } from './nucleo.svelte';
  import { listarInspecoes } from './inspecoes';
  import { modelosDaLista } from './modelos';
  import IconeApp from '$lib/ui/IconeApp.svelte';
  import { ir, type Tela } from './navegacao.svelte';

  const v = $derived(visao());
  const semComputador = $derived(!campo.pareamento && !!campo.dados);
  const inspecoes = $derived(listarInspecoes(campo.dados, campo.fila, campo.mudancas).length);
  const paraEnviar = $derived(aEnviar());

  /** Os ícones: a tela, o nome, a conta embaixo e o ícone próprio da área (fase 19, F19-R03: `icones-app.json`). */
  const icones = $derived<{ tela: Tela['nome']; nome: string; conta: string; desenho: string; destaque?: boolean }[]>([
    { tela: 'equipamentos', nome: 'Equipamentos', conta: `${v.equipamentos.length}`, desenho: 'equipamentos' },
    { tela: 'clientes', nome: 'Clientes', conta: `${v.clientes.length}`, desenho: 'clientes' },
    { tela: 'obras', nome: 'Obras', conta: `${v.obras.length}`, desenho: 'obras' },
    { tela: 'inspecoes', nome: 'Inspeções', conta: `${inspecoes}`, desenho: 'inspecoes' },
    { tela: 'modelos', nome: 'Modelos', conta: `${modelosDaLista(campo.dados).length}`, desenho: 'modelos' },
    { tela: 'fila', nome: 'Para enviar', conta: paraEnviar ? `${paraEnviar} esperando` : 'nada esperando', desenho: 'celular', destaque: paraEnviar > 0 },
    { tela: 'ajustes', nome: 'Ajustes', conta: semComputador ? 'sem o computador' : campo.pareamento ? 'pareado' : 'não pareado', desenho: 'ajustes' },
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
      <button class="flex min-h-32 flex-col items-center justify-center gap-2 rounded-[10px] border bg-superficie p-3 text-center active:bg-superficie-2
        {i.destaque ? 'border-alerta' : 'border-borda'}" onclick={() => ir({ nome: i.tela } as Tela)} data-icone={i.tela}>
        <IconeApp nome={i.desenho} tamanho={56} />
        <span class="font-semibold">{i.nome}</span>
        <span class="t-legenda {i.destaque ? 'text-alerta' : 'text-texto-3'}">{i.conta}</span>
      </button>
    {/each}
  </div>
</section>
