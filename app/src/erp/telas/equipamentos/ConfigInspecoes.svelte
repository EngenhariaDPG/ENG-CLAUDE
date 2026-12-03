<script lang="ts">
  // Configurações → Inspeções (fase 8, F8-R09: "o mais personalizável possível"):
  //   - os ajustes: quantos dias antes o Hoje e o sininho avisam (7 por padrão), o título, o rodapé e o
  //     logotipo do relatório em PDF;
  //   - os tipos de equipamento: o nome, a periodicidade padrão, os campos próprios (texto, número, data
  //     ou escolha) e o checklist modelo, com que a primeira inspeção de cada equipamento começa.
  //   - fase 11 (F11-R02): o tipo escolhe o modelo de checklist; sem modelo, vale o checklist do tipo.
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../../api';
  import type { Ajustes, DadosTipo, ModeloChecklist, TipoEquipamento } from '../../gerado/api';
  import { reduzirFoto } from '../../ui/inspecao/servico';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { periodicidade, TIPOS_DE_CAMPO, UNIDADES } from './comum';

  let ajustes = $state<Ajustes | null>(null);
  let tipos = $state<TipoEquipamento[]>([]);
  // o tipo aberto para editar (id nulo = novo)
  let editando = $state<{ id: number | null; dados: DadosTipo } | null>(null);
  let logo = $state<string | null>(null);
  // F11-R02: os modelos de checklist que o tipo pode escolher
  let modelos = $state<ModeloChecklist[]>([]);

  onMount(async () => {
    try {
      [ajustes, tipos, modelos] = await Promise.all([
        chamar('equipamento_ajustes_ver', {}),
        chamar('equipamento_tipo_listar', {}),
        chamar('equipamento_modelo_listar', {}),
      ]);
      mostrarLogo();
    } catch (e) {
      tratarErro(e);
    }
  });
  /** O logotipo guardado ("sha256.extensao" no cofre). */
  function mostrarLogo() {
    const [sha256, extensao] = ajustes?.relatorio_logo?.split('.') ?? [];
    logo = null;
    if (sha256 && extensao) chamar('inspecao_foto', { foto: { sha256, extensao } }).then((u) => (logo = u), () => {});
  }
  async function trocarLogo(arquivos: FileList | null) {
    const arq = arquivos?.[0];
    if (!arq || !ajustes) return;
    const f = await executar('inspecao_foto_guardar', { nome: 'logo.jpg', conteudo: await reduzirFoto(arq) });
    if (f) ajustes.relatorio_logo = `${f.sha256}.${f.extensao}`;
    mostrarLogo();
  }
  async function gravarAjustes() {
    if (!ajustes) return;
    const r = await executar('equipamento_ajustes_salvar', { dados: ajustes }, 'Ajustes das inspeções gravados');
    if (r) ajustes = r;
  }

  const novoTipo = (): DadosTipo => ({ nome: '', campos: [], checklist: [], periodicidade: { numero: 1, unidade: 'meses' } });
  async function gravarTipo() {
    if (!editando) return;
    const t = await executar('equipamento_tipo_salvar', { id: editando.id, dados: editando.dados }, 'Tipo gravado');
    if (!t) return;
    tipos = await chamar('equipamento_tipo_listar', {});
    editando = null;
  }
  async function arquivarTipo(t: TipoEquipamento) {
    if (await executar('equipamento_tipo_arquivar', { id: t.id, arquivar: true }, 'Tipo arquivado')) tipos = await chamar('equipamento_tipo_listar', {});
  }
  /** Os itens do checklist modelo como texto, um por linha (os ids ficam pela posição). */
  const checklistTexto = $derived(editando?.dados.checklist.map((c) => c.texto).join('\n') ?? '');
  function mudarChecklist(texto: string) {
    if (!editando) return;
    const antigos = editando.dados.checklist;
    editando.dados.checklist = texto.split('\n').map((l, k) => ({ id: antigos[k]?.texto === l ? antigos[k].id : '', texto: l })).filter((c) => c.texto.trim());
  }
</script>

{#if !ajustes}
  <Carregando />
{:else}
  <div class="space-y-6" data-config-inspecoes>
    <section class="space-y-3">
      <h2 class="font-semibold">Aviso e relatório</h2>
      <div class="grade-form">
        <Campo rotulo="Avisar quantos dias antes" dica="O Hoje e o sininho mostram as inspeções que vencem nesse prazo">
          <input class="input w-24" type="number" min="0" max="90" bind:value={ajustes.aviso_dias} />
        </Campo>
        <Campo rotulo="Título do relatório"><input class="input" bind:value={ajustes.relatorio_titulo} maxlength="160" /></Campo>
        <Campo rotulo="Rodapé do relatório" classe="inteiro" dica="Sai no pé de todas as páginas do PDF">
          <textarea class="input min-h-16" value={ajustes.relatorio_rodape ?? ''} oninput={(e) => ajustes && (ajustes.relatorio_rodape = e.currentTarget.value || null)}></textarea>
        </Campo>
        <Campo rotulo="Logotipo do relatório" classe="inteiro">
          <div class="flex items-center gap-3">
            {#if logo}<img class="h-12 rounded-[2px] border border-borda" src={logo} alt="Logotipo" />{/if}
            <label class="btn cursor-pointer">Escolher a imagem<input class="hidden" type="file" accept="image/*" onchange={(e) => trocarLogo(e.currentTarget.files)} /></label>
            {#if ajustes.relatorio_logo}<button class="btn btn-fantasma" onclick={() => { if (ajustes) ajustes.relatorio_logo = null; logo = null; }}>Sem logotipo</button>{/if}
          </div>
        </Campo>
      </div>
      <button class="btn btn-primario" onclick={gravarAjustes}>Gravar os ajustes</button>
    </section>

    <section class="space-y-3">
      <div class="flex items-center justify-between">
        <h2 class="font-semibold">Tipos de equipamento</h2>
        <button class="btn" onclick={() => (editando = { id: null, dados: novoTipo() })}>Novo tipo</button>
      </div>
      <table class="tabela" data-tipos>
        <thead><tr><th>Tipo</th><th>Periodicidade padrão</th><th>Campos próprios</th><th>Modelo de checklist</th><th>Em uso</th><th></th></tr></thead>
        <tbody>
          {#each tipos as t (t.id)}
            <tr>
              <td class="font-medium">{t.dados.nome}</td>
              <td class="t-legenda">{periodicidade(t.dados.periodicidade)}</td>
              <td class="t-legenda">{t.dados.campos.map((c) => c.rotulo).join(', ')}</td>
              <td class="t-legenda">{modelos.find((m) => m.id === t.dados.modelo_id)?.dados.nome ?? `${t.dados.checklist.length} itens próprios`}</td>
              <td class="num t-legenda">{t.equipamentos}</td>
              <td class="whitespace-nowrap text-right">
                <button class="btn btn-fantasma" onclick={() => (editando = { id: t.id, dados: structuredClone($state.snapshot(t.dados)) })}>Editar</button>
                {#if !t.equipamentos}<button class="btn btn-fantasma text-perigo" onclick={() => arquivarTipo(t)}>Arquivar</button>{/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>

      {#if editando}
        {@const d = editando.dados}
        <div class="t-cartao space-y-3" data-editar-tipo>
          <div class="grade-form">
            <Campo rotulo="Nome do tipo" obrigatorio><input class="input" bind:value={d.nome} maxlength="120" placeholder="Ex.: Balancim" /></Campo>
            <Campo rotulo="Inspeção a cada (padrão)">
              <div class="flex gap-2">
                <input class="input w-24" type="number" min="1" max="999" bind:value={d.periodicidade.numero} aria-label="Quantos" />
                <select class="input w-40" bind:value={d.periodicidade.unidade} aria-label="Unidade">{#each UNIDADES as [u, r] (u)}<option value={u}>{r}</option>{/each}</select>
              </div>
            </Campo>
          </div>
          <div class="space-y-2">
            <p class="rotulo">Campos próprios</p>
            {#each d.campos as c, k (k)}
              <div class="flex flex-wrap items-center gap-2" data-campo-proprio={k}>
                <input class="input w-56" bind:value={c.rotulo} placeholder="Ex.: Altura da torre (m)" aria-label="Nome do campo" />
                <select class="input w-32" bind:value={c.tipo} aria-label="Tipo do campo">{#each TIPOS_DE_CAMPO as [v, r] (v)}<option value={v}>{r}</option>{/each}</select>
                {#if c.tipo === 'escolha'}
                  <input class="input flex-1" value={c.opcoes.join(', ')} placeholder="Opções separadas por vírgula" aria-label="Opções"
                    oninput={(e) => (c.opcoes = e.currentTarget.value.split(',').map((o) => o.trim()).filter(Boolean))} />
                {/if}
                <button class="btn btn-fantasma text-perigo" onclick={() => (d.campos = d.campos.filter((_, j) => j !== k))}>Tirar</button>
              </div>
            {/each}
            <button class="btn" onclick={() => (d.campos = [...d.campos, { id: '', rotulo: '', tipo: 'texto', opcoes: [] }])}>Acrescentar campo</button>
          </div>
          <Campo rotulo="Modelo de checklist" classe="inteiro" dica="A inspeção nova começa pelas perguntas do modelo e o PDF sai pelo relatório dele">
            <div class="flex flex-wrap items-center gap-2">
              <select class="input w-96" value={d.modelo_id ?? ''} onchange={(e) => (d.modelo_id = e.currentTarget.value ? Number(e.currentTarget.value) : null)} data-modelo-do-tipo>
                <option value="">Sem modelo: os itens abaixo, um por linha</option>
                {#each modelos as m (m.id)}<option value={m.id}>{m.dados.nome}</option>{/each}
              </select>
              <a class="btn btn-fantasma" href="#/equipamentos/modelos">Modelos de checklist</a>
            </div>
          </Campo>
          {#if !d.modelo_id}
            <Campo rotulo="Checklist do tipo (um item por linha)" classe="inteiro" dica="A primeira inspeção de cada equipamento deste tipo começa por estes itens">
              <textarea class="input min-h-40" value={checklistTexto} oninput={(e) => mudarChecklist(e.currentTarget.value)}></textarea>
            </Campo>
          {/if}
          <div class="flex justify-end gap-2">
            <button class="btn" onclick={() => (editando = null)}>Cancelar</button>
            <button class="btn btn-primario" onclick={gravarTipo}>Gravar o tipo</button>
          </div>
        </div>
      {/if}
    </section>
  </div>
{/if}
