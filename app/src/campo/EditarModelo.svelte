<script lang="ts">
  // O modelo de checklist no celular (fase 16, F16-R03), com os mesmos editores do ERP: o nome, a norma, a descrição, as
  // perguntas, as assinaturas pedidas, o relatório e o laudo em blocos. Os temas e as imagens são os do ERP (o celular
  // não guarda tema novo nem sobe imagem). A prévia sai em PDF no celular, com os dados de exemplo.
  // "Salvar no celular" vira a mudança `modelo_novo` ou `modelo_editado` (a que ainda não foi enviada é trocada).
  // Com o modelo salvo, "Tipo de equipamento" cria o tipo que o usa (mudança `tipo_novo`), para o equipamento novo.
  import { untrack } from 'svelte';
  import type { DadosModelo, Periodicidade } from '../erp/gerado/api';
  import { toast } from '$lib/toast.svelte';
  import { UNIDADES } from '../erp/telas/equipamentos/comum';
  import EditorPerguntas from '../erp/telas/equipamentos/modelos/EditorPerguntas.svelte';
  import EditorRelatorio from '../erp/telas/equipamentos/modelos/EditorRelatorio.svelte';
  import { mover, tirar } from '../erp/telas/equipamentos/modelos/comum';
  import { comIds, doCelular, modeloDoZero, tipoDoModelo } from './modelos';
  import { abrirArquivo, previaModelo, textoDoErro } from './nativo';
  import { campo, corrigirNaFila, mudar, novaNaFila } from './nucleo.svelte';
  import { PRONTOS } from './prontos';
  import { idProvisorio } from './visao';

  let { id: inicial, pronto = null }: { id: number | null; pronto?: string | null } = $props();

  // o id do modelo (o provisório depois de salvar o novo) e o formulário
  // a tela é refeita a cada modelo aberto (`{#key}` no App): o id de entrada vale só no começo
  let id = $state<number | null>(untrack(() => inicial));
  const existente = (campo.dados?.modelos ?? []).find((m) => m.id === inicial);
  const doPronto = PRONTOS.find((p) => p.chave === pronto);
  let dados = $state<DadosModelo>(structuredClone(existente ? $state.snapshot(existente.dados) : modeloDoZero(doPronto?.dados)));
  let ocupado = $state(false);
  const temas = $derived(campo.dados?.temas ?? []);
  const biblioteca = $derived(campo.dados?.biblioteca ?? []);
  // os tipos que usam este modelo e o formulário do tipo novo
  const tipos = $derived(id == null ? [] : (campo.dados?.tipos ?? []).filter((t) => t.dados.modelo_id === id));
  let tipoNome = $state('');
  let periodicidade = $state<Periodicidade>({ numero: 1, unidade: 'meses' });

  /** O que falta para salvar (o ERP confere de novo na importação). */
  const falta = $derived(
    !dados.nome.trim() ? 'Dê um nome ao modelo' : !dados.itens.some((i) => i.texto.trim()) ? 'Escreva ao menos uma pergunta' : null,
  );

  /** Guarda no celular: o modelo novo, ou a correção (a que ainda não foi enviada é trocada). */
  async function salvar() {
    if (falta) return toast.erro(falta);
    ocupado = true;
    try {
      const d: DadosModelo = { ...($state.snapshot(dados) as DadosModelo), itens: comIds(dados.itens.filter((i) => i.texto.trim())) };
      dados = d;
      if (id == null) {
        id = idProvisorio();
        await mudar({ tipo: 'modelo_novo', dados: { local_id: id, dados: d, pronto: doPronto?.chave ?? null } });
      } else {
        const novo = novaNaFila(id);
        const corrigido = novo?.mudanca.tipo === 'modelo_novo'
          && (await corrigirNaFila(novo.uuid, { tipo: 'modelo_novo', dados: { ...novo.mudanca.dados, dados: d } }));
        const espera = campo.mudancas.find((m) => !m.enviada && m.mudanca.tipo === 'modelo_editado' && m.mudanca.dados.modelo === id);
        if (!corrigido && !(espera && (await corrigirNaFila(espera.uuid, { tipo: 'modelo_editado', dados: { modelo: id, dados: d } })))) {
          await mudar({ tipo: 'modelo_editado', dados: { modelo: id, dados: d } });
        }
      }
      tipoNome ||= d.nome;
      toast.ok('Modelo guardado no celular: vai para o ERP na sincronia');
    } catch (x) {
      toast.erro(textoDoErro(x));
    } finally {
      ocupado = false;
    }
  }

  /** O tipo de equipamento novo com este modelo. */
  async function criarTipo() {
    if (id == null || !tipoNome.trim()) return;
    try {
      await mudar({ tipo: 'tipo_novo', dados: { local_id: idProvisorio(), dados: tipoDoModelo(tipoNome, id, $state.snapshot(dados) as DadosModelo, $state.snapshot(periodicidade)) } });
      toast.ok('Tipo guardado no celular: já aparece no equipamento novo');
      tipoNome = '';
    } catch (x) {
      toast.erro(textoDoErro(x));
    }
  }

  /** A prévia em PDF (o relatório da inspeção ou o laudo), aberta no leitor de PDF do celular. */
  async function previa(laudo: boolean) {
    const d = campo.dados;
    if (!d) return;
    try {
      const pdf = await previaModelo({
        modelo: $state.snapshot(dados) as DadosModelo, laudo, titulo: d.ajustes.relatorio_titulo, rodape: d.ajustes.relatorio_rodape,
        empresa: d.empresa, logo: d.logo, imagens: d.imagens ?? [],
      });
      await abrirArquivo(`previa-${laudo ? 'laudo' : 'relatorio'}.pdf`, 'application/pdf', pdf);
    } catch (x) {
      toast.erro(textoDoErro(x));
    }
  }
</script>

<section class="space-y-3" data-editar-modelo={id ?? 'novo'}>
  {#if existente?.pronto || doPronto}
    <p class="rounded-[2px] border border-alerta bg-alerta-suave p-2 t-legenda" data-aviso-pronto>
      Veio de um modelo pronto. Confira cada pergunta com a norma em vigor e com o manual do fabricante antes do uso.</p>
  {/if}
  {#if id != null && doCelular(campo.dados, id)}<p class="t-legenda text-alerta">Modelo novo do celular: entra no ERP na importação.</p>{/if}

  <div class="t-cartao space-y-2">
    <label class="block t-legenda text-texto-2">Nome do modelo
      <input class="input mt-1 w-full" bind:value={dados.nome} maxlength="160" placeholder="Ex.: Betoneira — NR-12" data-nome /></label>
    <label class="block t-legenda text-texto-2">Norma
      <input class="input mt-1 w-full" value={dados.norma ?? ''} oninput={(e) => (dados.norma = e.currentTarget.value || null)} maxlength="200" data-norma /></label>
    <label class="block t-legenda text-texto-2">Descrição
      <textarea class="input mt-1 w-full" rows="2" value={dados.descricao ?? ''} oninput={(e) => (dados.descricao = e.currentTarget.value || null)} maxlength="1000"></textarea></label>
  </div>

  <div class="t-cartao space-y-2 overflow-x-auto">
    <h2 class="font-semibold">Perguntas</h2>
    <EditorPerguntas bind:itens={dados.itens} />
  </div>

  <div class="t-cartao space-y-2" data-assinaturas-pedidas>
    <h2 class="font-semibold">Assinaturas pedidas</h2>
    {#each dados.assinaturas as a, k (k)}
      <div class="flex flex-wrap items-center gap-2">
        <input class="input min-w-0 flex-1" bind:value={a.papel} maxlength="80" placeholder="Ex.: Responsável na obra" aria-label="Papel de quem assina" />
        <label class="flex items-center gap-1 t-legenda"><input type="checkbox" bind:checked={a.obrigatoria} /> Obrigatória</label>
        <button class="btn min-h-11" aria-label="Subir" disabled={k === 0} onclick={() => (dados.assinaturas = mover(dados.assinaturas, k, -1))}>↑</button>
        <button class="btn min-h-11 text-perigo" onclick={() => (dados.assinaturas = tirar(dados.assinaturas, k))}>Tirar</button>
      </div>
    {/each}
    {#if dados.assinaturas.length < 6}
      <button class="btn min-h-11 w-full justify-center" onclick={() => (dados.assinaturas = [...dados.assinaturas, { papel: '', obrigatoria: false }])}>Acrescentar assinatura</button>
    {/if}
  </div>

  <div class="t-cartao space-y-2 overflow-x-auto">
    <h2 class="font-semibold">Relatório em PDF</h2>
    <EditorRelatorio bind:relatorio={dados.relatorio} {biblioteca} {temas} />
    <button class="btn min-h-11 w-full justify-center" onclick={() => previa(false)} data-previa-relatorio>Prévia do relatório em PDF</button>
  </div>

  <div class="t-cartao space-y-2 overflow-x-auto" data-editor-laudo>
    <h2 class="font-semibold">Laudo técnico</h2>
    <p class="t-legenda text-texto-2">Aceita também {'{laudo}'}, {'{conclusao}'} e {'{norma}'}.</p>
    <EditorRelatorio bind:relatorio={dados.laudo} {biblioteca} {temas} laudo />
    <button class="btn min-h-11 w-full justify-center" onclick={() => previa(true)} data-previa-laudo>Prévia do laudo em PDF</button>
  </div>

  {#if falta}<p class="t-legenda text-alerta">{falta}</p>{/if}
  <button class="btn btn-primario min-h-12 w-full justify-center" disabled={ocupado || !!falta} onclick={salvar} data-salvar-modelo>Salvar no celular</button>

  {#if id != null}
    <div class="t-cartao space-y-2" data-tipo-do-modelo>
      <h2 class="font-semibold">Tipos de equipamento com este modelo</h2>
      {#each tipos as t (t.id)}<p class="t-texto" data-tipo={t.id}>{t.dados.nome}{doCelular(campo.dados, t.id) ? ' (novo, a enviar)' : ''}</p>{/each}
      {#if !tipos.length}<p class="t-legenda text-texto-3">Nenhum tipo usa este modelo. Crie um para usar no equipamento novo.</p>{/if}
      <input class="input w-full" bind:value={tipoNome} maxlength="120" placeholder="Nome do tipo (ex.: Betoneira)" aria-label="Nome do tipo" data-tipo-nome />
      <div class="flex items-center gap-2">
        <span class="t-legenda text-texto-2">Inspecionar a cada</span>
        <input class="input w-20" type="number" min="1" bind:value={periodicidade.numero} aria-label="Número" />
        <select class="input min-w-0 flex-1" bind:value={periodicidade.unidade} aria-label="Unidade">
          {#each UNIDADES as [u, r] (u)}<option value={u}>{r}</option>{/each}
        </select>
      </div>
      <button class="btn min-h-11 w-full justify-center" disabled={!tipoNome.trim() || periodicidade.numero < 1} onclick={criarTipo} data-criar-tipo>Criar o tipo de equipamento</button>
    </div>
  {/if}
</section>
