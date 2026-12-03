<script lang="ts">
  // Modelos de checklist (fase 11, F11-R02, F11-R04 e F11-R06): os modelos do Denys, com as perguntas e o relatório
  // montado com blocos; os modelos prontos por norma para copiar; e a biblioteca de imagens do relatório. A linha abre
  // o modelo. Copiar e arquivar ficam na linha; nada é apagado (o arquivado volta em "Ver arquivados").
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { ImagemRelatorio, ModeloChecklist, ModeloPronto } from '../gerado/api';
  import { ir } from '$lib/rota.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import BibliotecaImagens from './equipamentos/modelos/BibliotecaImagens.svelte';

  let lista = $state<ModeloChecklist[] | null>(null);
  let prontos = $state<ModeloPronto[]>([]);
  let imagens = $state<ImagemRelatorio[]>([]);
  let busca = $state('');
  let arquivados = $state(false);

  async function carregar() {
    try {
      lista = await chamar('equipamento_modelo_listar', { arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => {
    carregar();
    chamar('equipamento_modelo_prontos', {}).then((p) => (prontos = p), tratarErro);
    chamar('equipamento_imagem_listar', {}).then((i) => (imagens = i), tratarErro);
  });
  const vistos = $derived(
    (lista ?? []).filter((m) => !busca || `${m.dados.nome} ${m.dados.norma ?? ''}`.toLowerCase().includes(busca.toLowerCase())),
  );

  async function copiar(m: ModeloChecklist) {
    const c = await executar('equipamento_modelo_copiar', { id: m.id }, 'Modelo copiado');
    if (c) ir(`/equipamentos/modelos/${c.id}`);
  }
  async function arquivar(m: ModeloChecklist, arquivar: boolean) {
    if (await executar('equipamento_modelo_arquivar', { id: m.id, arquivar }, arquivar ? 'Modelo arquivado' : 'Modelo de volta')) carregar();
  }
  /** [F11-R06] copia o modelo pronto para os modelos do Denys e abre (a ficha avisa para conferir). */
  async function usar(p: ModeloPronto) {
    const m = await executar('equipamento_modelo_usar_pronto', { chave: p.chave }, 'Modelo pronto copiado: confira antes de usar');
    if (m) ir(`/equipamentos/modelos/${m.id}`);
  }
</script>

<MoldeLista titulo="Modelos de checklist" explicacao="As perguntas de cada tipo de equipamento e o relatório em PDF montado com blocos. O tipo de equipamento escolhe o modelo; a inspeção nova começa por ele."
  bind:busca dicaBusca="Buscar pelo nome ou pela norma">
  {#snippet filtros()}
    <label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivados} onchange={carregar} /> Ver arquivados</label>
  {/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => ir('/equipamentos/modelos/novo')}>Novo modelo</button>{/snippet}
  {#if !lista}
    <Carregando />
  {:else if !vistos.length}
    <Vazio titulo={busca || arquivados ? 'Nada encontrado' : 'Nenhum modelo ainda'}
      texto={busca || arquivados ? '' : 'Comece por um modelo pronto aqui embaixo ou monte o seu.'} />
  {:else}
    <table class="tabela" data-modelos>
      <thead><tr><th>Modelo</th><th>Norma</th><th>Perguntas</th><th>Assinaturas</th><th>Tipos</th><th></th></tr></thead>
      <tbody>
        {#each vistos as m (m.id)}
          <tr class="clicavel" onclick={() => ir(`/equipamentos/modelos/${m.id}`)} data-modelo={m.id}>
            <td class="font-medium">{m.dados.nome} {#if m.pronto}<Badge texto="veio pronto" tom="amarelo" />{/if}</td>
            <td class="t-legenda">{m.dados.norma ?? ''}</td>
            <td class="num t-legenda">{m.dados.itens.length}</td>
            <td class="t-legenda">{m.dados.assinaturas.map((a) => a.papel).join(', ')}</td>
            <td class="num t-legenda">{m.tipos}</td>
            <td class="whitespace-nowrap text-right" onclick={(e) => e.stopPropagation()}>
              <button class="btn btn-fantasma" onclick={() => copiar(m)}>Copiar</button>
              {#if m.arquivado}
                <button class="btn btn-fantasma" onclick={() => arquivar(m, false)}>Desarquivar</button>
              {:else if !m.tipos}
                <button class="btn btn-fantasma text-perigo" onclick={() => arquivar(m, true)}>Arquivar</button>
              {/if}
            </td>
          </tr>
        {/each}
      </tbody>
    </table>
  {/if}
  {#snippet depois()}
    <section class="t-cartao mt-4 space-y-2" data-prontos>
      <h2 class="font-semibold">Modelos prontos por norma</h2>
      <p class="t-legenda text-texto-2">Um ponto de partida: copie, confira as perguntas com a norma em vigor e o manual do fabricante, e ajuste.</p>
      <table class="tabela">
        <tbody>
          {#each prontos as p (p.chave)}
            <tr data-pronto={p.chave}>
              <td class="font-medium">{p.dados.nome.replace(' (pronto)', '')}</td>
              <td class="t-legenda">{p.dados.norma}</td>
              <td class="num t-legenda">{p.dados.itens.length} perguntas</td>
              <td class="text-right"><button class="btn" onclick={() => usar(p)}>Usar este</button></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </section>
    <section class="t-cartao mt-4 space-y-2">
      <h2 class="font-semibold">Imagens do relatório</h2>
      <p class="t-legenda text-texto-2">O logo, o selo do CREA, o carimbo: os blocos de imagens dos modelos escolhem daqui. O logo do cliente fica na ficha do cliente.</p>
      <BibliotecaImagens bind:imagens />
    </section>
  {/snippet}
</MoldeLista>
