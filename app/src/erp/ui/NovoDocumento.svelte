<script lang="ts">
  // "Novo documento": a ficha e o arquivo (opcional: dá para cadastrar a ART agora e anexar o PDF
  // depois). No programa instalado o arquivo vem da janela do Windows (qualquer tamanho, DWG, PDF,
  // foto…); no navegador, do campo de arquivo (até 100 MB). Aberto pelo contrato, pela OS, pelo
  // orçamento ou pelo cliente, "de quem" já vem preenchido e travado.
  import { chamar, noDesktop } from '../api';
  import type { AlvoDocumento, DadosDocumento, DocumentoCompleto, TipoDeDocumento } from '../gerado/api';
  import { paraErro } from '$lib/canal';
  import { toast } from '$lib/toast.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import Ficha from '../telas/documentos/Ficha.svelte';
  import { prepararArquivo } from '../telas/documentos/comum';

  let {
    aberto = $bindable(false),
    alvo = 'empresa',
    alvoId = null,
    alvoNome = '',
    tipo = 'outro',
    titulo = '',
    onsalvo,
  }: {
    aberto?: boolean;
    alvo?: AlvoDocumento;
    alvoId?: number | null;
    alvoNome?: string;
    tipo?: TipoDeDocumento;
    titulo?: string;
    onsalvo?: (d: DocumentoCompleto) => void;
  } = $props();

  const vazio = (): DadosDocumento => ({ tipo, titulo, numero: null, emitido_em: null, validade: null, alvo, alvo_id: alvoId, observacoes: null });
  let dados = $state<DadosDocumento>(vazio());
  let arquivo = $state<Awaited<ReturnType<typeof prepararArquivo>>>(null);
  let campo = $state<HTMLInputElement | undefined>();
  let erros = $state<Record<string, string>>({});
  let ocupado = $state(false);

  // cada vez que abre, começa do zero (com o que a tela que abriu sugeriu)
  $effect(() => {
    if (aberto) {
      dados = vazio();
      arquivo = null;
      erros = {};
    }
  });

  async function escolher() {
    const a = await prepararArquivo(campo?.files?.[0] ?? null);
    if (!a) return;
    arquivo = a;
    // sem título ainda: o nome do arquivo sem a extensão
    if (!dados.titulo.trim()) dados.titulo = a.mostrar.replace(/\.[^.]+$/, '');
  }

  async function salvar() {
    erros = {};
    ocupado = true;
    try {
      const arq = arquivo ? { caminho: arquivo.caminho, nome: arquivo.nome, conteudo: arquivo.conteudo } : null;
      const r = arq ? await chamar('documento_anexar', { dados, arquivo: arq }) : await chamar('documento_salvar', { dados });
      toast.ok(arq ? 'Documento anexado' : 'Documento cadastrado (anexe o arquivo quando tiver)');
      aberto = false;
      onsalvo?.(r);
    } catch (e) {
      // o erro de um campo aparece embaixo do campo, e no aviso
      const err = paraErro(e);
      if (err.campo) erros = { [err.campo]: err.message };
      toast.erro(err.message);
    } finally {
      ocupado = false;
    }
  }
</script>

<Modal bind:aberto titulo="Novo documento" largura="max-w-2xl" onenviar={salvar}>
  <Ficha bind:dados travado={alvo !== 'empresa' && alvoId !== null} {alvoNome} {erros} />
  <div class="mt-4 rounded-[2px] border border-dashed border-borda p-3">
    <div class="rotulo">Arquivo</div>
    <div class="flex flex-wrap items-center gap-2 text-[13px]">
      {#if noDesktop}
        <button class="btn" onclick={escolher}>Escolher arquivo…</button>
      {:else}
        <input bind:this={campo} type="file" class="text-[12px]" onchange={escolher} />
      {/if}
      {#if arquivo}<span class="font-medium">{arquivo.mostrar}</span>{:else}<span class="text-texto-3">PDF, DWG, foto, planilha… (opcional agora)</span>{/if}
      {#if erros.arquivo}<span class="text-perigo">{erros.arquivo}</span>{/if}
    </div>
  </div>
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-primario" disabled={ocupado} onclick={salvar}>{ocupado ? 'Guardando…' : arquivo ? 'Anexar' : 'Cadastrar'}</button>
  {/snippet}
</Modal>
