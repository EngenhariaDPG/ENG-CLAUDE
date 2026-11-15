<script lang="ts">
  // Uma sugestão de texto da IA (0.8, ADR 0044): o botão pede, o quadro mostra o texto e de onde veio
  // (da IA ou do caminho sem IA, com o aviso), e a pessoa decide — "Usar este texto" põe no campo,
  // "Copiar" copia (quando não há campo, como no resumo do contrato), "Descartar" some. Nada grava
  // sozinho: o campo só é salvo pelo botão Salvar da tela.
  import { chamar, tratarErro } from '../api';
  import { toast } from '$lib/toast.svelte';

  type Cmd = 'sugestao_apresentacao' | 'sugestao_relato' | 'sugestao_resumo_contrato';
  let {
    cmd,
    id,
    rotulo = 'Sugerir com a IA',
    onusar,
    desligado = false,
    dica = '',
  }: {
    /** O comando da sugestão. */
    cmd: Cmd;
    /** O registro (orçamento, OS, contrato). */
    id: number | null;
    rotulo?: string;
    /** Recebe o texto aceito (sem isto, o quadro oferece "Copiar"). */
    onusar?: (texto: string) => void;
    desligado?: boolean;
    /** Explica de onde a sugestão parte (ex.: "a partir do que está salvo"). */
    dica?: string;
  } = $props();

  let carregando = $state(false);
  let s = $state<{ valor: string; com_ia: boolean; aviso: string | null } | null>(null);

  async function sugerir() {
    if (id === null) return;
    carregando = true;
    try {
      s = await chamar(cmd, { id });
    } catch (e) {
      tratarErro(e);
    }
    carregando = false;
  }
  async function copiar() {
    try {
      await navigator.clipboard.writeText(s?.valor ?? '');
      toast.ok('Copiado');
    } catch {
      toast.erro('Não deu para copiar; selecione o texto e use Ctrl+C');
    }
  }
</script>

<button type="button" class="btn btn-sm" disabled={desligado || carregando || id === null} title={dica} onclick={sugerir}>
  {carregando ? 'Pensando…' : rotulo}
</button>
{#if s}
  <div class="mt-2 rounded-[2px] border border-acento/40 bg-acento-suave/30 p-3 text-[13px]">
    <div class="mb-1 text-[11px] text-texto-3">{s.com_ia ? 'Sugestão da IA — confira antes de usar' : (s.aviso ?? 'Sugestão sem a IA')}</div>
    <p class="whitespace-pre-wrap select-text">{s.valor}</p>
    <div class="mt-2 flex gap-2">
      {#if onusar}<button type="button" class="btn btn-primario btn-sm" onclick={() => { onusar?.(s?.valor ?? ''); s = null; }}>Usar este texto</button>
      {:else}<button type="button" class="btn btn-primario btn-sm" onclick={copiar}>Copiar</button>{/if}
      <button type="button" class="btn btn-fantasma btn-sm" onclick={() => (s = null)}>Descartar</button>
    </div>
  </div>
{/if}
