<script lang="ts">
  // A ficha do modelo de checklist (fase 11, F11-R02 a F11-R04; o laudo, fase 12, F12-R02): o nome, a norma, a descrição, as perguntas, as
  // assinaturas pedidas e o relatório montado com blocos, com a prévia em PDF ao lado. A prévia usa dados de exemplo
  // e refaz meio segundo depois da última mudança. O modelo que veio pronto mostra o aviso de conferir antes de usar.
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { DadosModelo, ImagemRelatorio, ModeloChecklist } from '../gerado/api';
  import { paraErro } from '$lib/canal';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import CabecalhoFicha from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import EditorPerguntas from './equipamentos/modelos/EditorPerguntas.svelte';
  import EditorRelatorio from './equipamentos/modelos/EditorRelatorio.svelte';
  import { modeloNovo, mover, tirar } from './equipamentos/modelos/comum';

  let { id }: { id?: number } = $props();
  let modelo = $state<ModeloChecklist | null>(null);
  let dados = $state<DadosModelo | null>(null);
  let imagens = $state<ImagemRelatorio[]>([]);
  let erros = $state<Record<string, string>>({});
  // a prévia: o endereço do PDF (blob) ou o motivo de não sair
  let previa = $state<string | null>(null);
  let motivo = $state<string | null>(null);
  let gerando = $state(false);
  // a prévia mostra o relatório da inspeção ou o laudo (fase 12)
  let qual = $state<'relatorio' | 'laudo'>('relatorio');

  function mostrar(m: ModeloChecklist | null) {
    modelo = m;
    dados = structuredClone($state.snapshot(m?.dados ?? modeloNovo()));
  }
  onMount(() => {
    chamar('equipamento_imagem_listar', {}).then((i) => (imagens = i), tratarErro);
    if (id) chamar('equipamento_modelo_ver', { id }).then(mostrar, tratarErro);
    else mostrar(null);
  });
  const mudou = $derived(!!dados && JSON.stringify(dados) !== JSON.stringify(modelo?.dados ?? modeloNovo()));

  // [F11-R03] a prévia a cada mudança (meio segundo depois da última)
  let espera: ReturnType<typeof setTimeout> | undefined;
  $effect(() => {
    const atual = dados ? JSON.stringify(dados) : null;
    void qual;
    clearTimeout(espera);
    if (atual) espera = setTimeout(() => gerarPrevia(atual), 500);
  });
  async function gerarPrevia(json: string) {
    gerando = true;
    try {
      const url = await chamar('equipamento_modelo_previa', { dados: JSON.parse(json), laudo: qual === 'laudo' });
      const blob = await (await fetch(url)).blob();
      if (previa) URL.revokeObjectURL(previa);
      previa = URL.createObjectURL(blob);
      motivo = null;
    } catch (e) {
      // o modelo ainda incompleto (sem nome, pergunta sem texto): a prévia diz o porquê e espera
      motivo = paraErro(e).message;
    } finally {
      gerando = false;
    }
  }
  onDestroy(() => {
    clearTimeout(espera);
    if (previa) URL.revokeObjectURL(previa);
  });

  async function gravar() {
    if (!dados) return;
    erros = {};
    try {
      const m = await chamar('equipamento_modelo_salvar', { id: modelo?.id ?? null, dados });
      toast.ok('Modelo gravado');
      if (!modelo) ir(`/equipamentos/modelos/${m.id}`);
      mostrar(m);
    } catch (e) {
      const x = paraErro(e);
      if (x.campo) erros = { [x.campo]: x.message };
      toast.erro(x.message);
    }
  }
  async function copiar() {
    if (!modelo) return;
    const c = await executar('equipamento_modelo_copiar', { id: modelo.id }, 'Modelo copiado');
    if (c) ir(`/equipamentos/modelos/${c.id}`);
  }
  async function arquivar(arq: boolean) {
    if (!modelo) return;
    const m = await executar('equipamento_modelo_arquivar', { id: modelo.id, arquivar: arq }, arq ? 'Modelo arquivado' : 'Modelo de volta');
    if (m) mostrar(m);
  }
  const acoes = $derived(
    !modelo ? [] : [
      { rotulo: 'Copiar o modelo', acao: copiar },
      modelo.arquivado ? { rotulo: 'Desarquivar', acao: () => arquivar(false) } : { rotulo: 'Arquivar', perigo: true, desligada: modelo.tipos > 0, acao: () => arquivar(true) },
    ],
  );
</script>

<div class="w-full space-y-4 px-6 py-5">
  {#if !dados}
    <Carregando />
  {:else}
    <CabecalhoFicha caminho={[{ rotulo: 'Modelos de checklist', href: '#/equipamentos/modelos' }, { rotulo: dados.nome || 'Novo modelo' }]}
      titulo={dados.nome || 'Novo modelo'} {acoes}
      situacao={modelo?.arquivado ? { texto: 'arquivado', tom: 'cinza' } : modelo ? { texto: `${modelo.tipos} tipo(s)`, tom: modelo.tipos ? 'azul' : 'cinza' } : undefined}>
      {#snippet botoes()}
        <button class="btn" disabled={!mudou} onclick={() => mostrar(modelo)}>Desfazer</button>
        <button class="btn btn-primario" disabled={!mudou && !!modelo} onclick={gravar} data-gravar-modelo>Gravar o modelo</button>
      {/snippet}
    </CabecalhoFicha>

    {#if modelo?.pronto}
      <div class="rounded-[2px] border border-alerta bg-alerta-suave p-3 t-texto" data-aviso-pronto>
        Este modelo veio pronto. Confira cada pergunta com a versão da norma em vigor e com o manual do fabricante antes do primeiro uso.
      </div>
    {/if}

    <div class="grid gap-4 xl:grid-cols-[minmax(0,1fr)_minmax(0,1fr)]">
      <div class="space-y-4">
        <section class="t-cartao grade-form">
          <Campo rotulo="Nome do modelo" obrigatorio erro={erros.nome}><input class="input" bind:value={dados.nome} maxlength="160" placeholder="Ex.: Betoneira — NR-12" data-nome /></Campo>
          <Campo rotulo="Norma" dica="As normas de referência do modelo"><input class="input" value={dados.norma ?? ''} oninput={(e) => dados && (dados.norma = e.currentTarget.value || null)} maxlength="200" /></Campo>
          <Campo rotulo="Descrição" classe="inteiro"><textarea class="input min-h-16" value={dados.descricao ?? ''} oninput={(e) => dados && (dados.descricao = e.currentTarget.value || null)} maxlength="1000"></textarea></Campo>
        </section>

        <section class="t-cartao space-y-2">
          <h2 class="font-semibold">Perguntas</h2>
          {#if erros.itens}<p class="t-legenda text-perigo">{erros.itens}</p>{/if}
          <EditorPerguntas bind:itens={dados.itens} />
        </section>

        <section class="t-cartao space-y-2" data-assinaturas-pedidas>
          <h2 class="font-semibold">Assinaturas pedidas</h2>
          <p class="t-legenda text-texto-2">Quem assina com o dedo no celular, no fim da inspeção. A obrigatória não deixa concluir sem ela.</p>
          {#each dados.assinaturas as a, k (k)}
            <div class="flex flex-wrap items-center gap-2">
              <input class="input w-72" bind:value={a.papel} maxlength="80" placeholder="Ex.: Responsável na obra" aria-label="Papel de quem assina" />
              <label class="flex items-center gap-1 t-legenda"><input type="checkbox" bind:checked={a.obrigatoria} /> Obrigatória</label>
              <button class="btn btn-fantasma" aria-label="Subir" disabled={k === 0} onclick={() => dados && (dados.assinaturas = mover(dados.assinaturas, k, -1))}>↑</button>
              <button class="btn btn-fantasma text-perigo" onclick={() => dados && (dados.assinaturas = tirar(dados.assinaturas, k))}>Tirar</button>
            </div>
          {/each}
          {#if erros.assinaturas}<p class="t-legenda text-perigo">{erros.assinaturas}</p>{/if}
          {#if dados.assinaturas.length < 6}
            <button class="btn" onclick={() => dados && (dados.assinaturas = [...dados.assinaturas, { papel: '', obrigatoria: false }])}>Acrescentar assinatura</button>
          {/if}
        </section>

        <section class="t-cartao space-y-2">
          <h2 class="font-semibold">Relatório em PDF</h2>
          {#if erros.relatorio || erros.blocos || erros.cor}<p class="t-legenda text-perigo">{erros.relatorio ?? erros.blocos ?? erros.cor}</p>{/if}
          <EditorRelatorio bind:relatorio={dados.relatorio} biblioteca={imagens} />
        </section>

        <!-- fase 12 (F12-R02): o laudo técnico, com os mesmos blocos e o bloco "Conclusão" -->
        <section class="t-cartao space-y-2" data-editor-laudo>
          <h2 class="font-semibold">Laudo técnico</h2>
          <p class="t-legenda text-texto-2">O laudo que sai de cada inspeção deste modelo. Aceita também {'{laudo}'}, {'{conclusao}'} e {'{norma}'}.</p>
          {#if erros.laudo}<p class="t-legenda text-perigo">{erros.laudo}</p>{/if}
          <EditorRelatorio bind:relatorio={dados.laudo} biblioteca={imagens} laudo />
        </section>
      </div>

      <section class="t-cartao space-y-2 xl:sticky xl:top-4 xl:self-start" data-previa>
        <div class="flex items-center justify-between">
          <h2 class="font-semibold">Prévia</h2>
          <select class="input w-48" bind:value={qual} aria-label="Prévia de qual documento" data-qual-previa>
            <option value="relatorio">Relatório da inspeção</option>
            <option value="laudo">Laudo técnico</option>
          </select>
          <span class="t-legenda text-texto-3">{gerando ? 'Refazendo…' : 'Dados de exemplo'}</span>
        </div>
        {#if motivo}<p class="t-legenda text-alerta" data-motivo-previa>{motivo}</p>{/if}
        {#if previa}
          <iframe src={previa} title="Prévia do relatório" class="h-[80vh] w-full rounded-[2px] border border-borda bg-white"></iframe>
        {:else if !motivo}
          <Carregando />
        {/if}
      </section>
    </div>
  {/if}
</div>
