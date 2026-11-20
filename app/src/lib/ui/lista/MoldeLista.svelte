<script lang="ts">
  // [F6-R02] O molde de toda lista dos dois programas (docs/acabamento/fase-6.md). Quem aprendeu uma
  // lista sabe usar todas:
  //
  //   Título                                    (t-pagina)
  //   uma linha de explicação                   (t-texto, cor secundária)
  //   [busca........] [filtros]        [outras] [AÇÃO PRINCIPAL]
  //   Aba 12 | Aba 3 | Aba 0                          resumo à direita
  //   ┌ a lista (tabela ou cartões): a linha inteira abre a ficha ┐
  //
  // A busca espera 300 ms depois da última tecla e chama `onbuscar` (a tela recarrega ou filtra).
  // A ação principal vem no snippet `acao` e é a única azul da tela; as outras ações (`outras`) são
  // botões comuns. As abas levam a contagem (`contagem` de cada uma). A revisão automática das telas
  // (`tools/ponta_a_ponta/revisao.py`) confere tudo isso nas telas de lista.
  //
  // Opcionais: `numeros` (os cartões de número, entre a explicação e a busca), `depois` (um quadro
  // abaixo da lista) e `semFicha` (a fila de trabalho cujas linhas têm os próprios botões e não
  // abrem uma ficha, como as Entradas: a revisão não cobra a linha clicável). `embutida` é a lista
  // dentro da aba de outra tela (A receber, no Financeiro): sem o título (a aba é o título) e sem a
  // margem da página; a explicação, a busca, as abas e a ação continuam no mesmo lugar.
  import type { Snippet } from 'svelte';
  import Abas from '../Abas.svelte';

  type Aba = { id: string; rotulo: string; contagem?: number };
  let {
    titulo,
    explicacao,
    busca = $bindable(''),
    dicaBusca = 'Buscar',
    onbuscar,
    abas = [],
    aba = $bindable(''),
    acao,
    outras,
    filtros,
    resumo,
    numeros,
    depois,
    semFicha = false,
    idBusca,
    embutida = false,
    children,
  }: {
    /** O nome da lista (a mesma palavra do menu). */
    titulo: string;
    /** Uma linha dizendo o que a lista mostra e para que serve. */
    explicacao: string;
    /** O texto da busca. */
    busca?: string;
    /** O que a busca acha ("Buscar por código, título ou cliente"). */
    dicaBusca?: string;
    /** Chamado 300 ms depois da última tecla na busca. */
    onbuscar?: (texto: string) => void;
    /** As abas de filtro, com a contagem. Sem abas, a linha delas não aparece. */
    abas?: Aba[];
    /** A aba escolhida. */
    aba?: string;
    /** A ação principal (um só botão `btn btn-primario`). */
    acao?: Snippet;
    /** Outras ações, em botões comuns, à esquerda da principal. */
    outras?: Snippet;
    /** Filtros além das abas (um select, "Ver arquivados"), ao lado da busca. */
    filtros?: Snippet;
    /** Um número de resumo à direita das abas ("Esperando resposta: R$ …"). */
    resumo?: Snippet;
    /** Os cartões de número, entre a explicação e a busca. */
    numeros?: Snippet;
    /** Um quadro abaixo da lista. */
    depois?: Snippet;
    /** As linhas não abrem ficha (fila de trabalho com botões na linha). */
    semFicha?: boolean;
    /** O id do campo de busca (para atalhos de teclado da tela). */
    idBusca?: string;
    /** A lista dentro da aba de outra tela: sem título nem margem de página. */
    embutida?: boolean;
    /** A lista. */
    children: Snippet;
  } = $props();

  let espera: ReturnType<typeof setTimeout> | undefined;
  function digitar() {
    clearTimeout(espera);
    espera = setTimeout(() => onbuscar?.(busca), 300);
  }
</script>

<div class="w-full space-y-3 {embutida ? '' : 'px-6 py-5'}" data-molde-lista data-sem-ficha={semFicha || undefined} aria-label={titulo}>
  <div>
    {#if !embutida}<h1 class="t-pagina font-semibold">{titulo}</h1>{/if}
    <p class="t-texto text-texto-2" data-explicacao>{explicacao}</p>
  </div>
  {@render numeros?.()}
  <div class="flex flex-wrap items-center gap-2">
    <input id={idBusca} class="input w-96 max-w-full" placeholder={dicaBusca} aria-label={dicaBusca} bind:value={busca} oninput={digitar} data-busca />
    {@render filtros?.()}
    <div class="ml-auto flex items-center gap-2" data-acoes>
      {@render outras?.()}
      {@render acao?.()}
    </div>
  </div>
  {#if abas.length || resumo}
    <div class="flex flex-wrap items-end gap-3">
      {#if abas.length}<Abas {abas} bind:atual={aba} />{/if}
      {#if resumo}<span class="ml-auto pb-2 t-legenda text-texto-2">{@render resumo()}</span>{/if}
    </div>
  {/if}
  <section class="card" data-lista>
    {@render children()}
  </section>
  {@render depois?.()}
</div>
