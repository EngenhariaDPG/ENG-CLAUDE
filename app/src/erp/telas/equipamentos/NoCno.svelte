<script lang="ts">
  // A obra no Cadastro Nacional de Obras da Receita (fase 9, F9-R02): o que a última conferência achou (a
  // situação, desde quando, o início e o responsável) e a ação "Conferir no CNO", que baixa o arquivo aberto da
  // Receita em segundo plano (a barra mostra o andamento; o ERP também confere sozinho uma vez por semana).
  // Usado na ficha da obra (`compacto` = só o botão e a data, na lista das obras).
  import { onDestroy, onMount } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { EstadoCno, NoCno } from '../../gerado/api';
  import { cnpj, data as dataBr, dataHora } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import BarraProgresso from '$lib/ui/BarraProgresso.svelte';
  import { chaveCno, cnoFormatado, SITUACAO_CNO } from './comum';

  let { numero = null, no_cno = null, compacto = false, onconferido }: {
    numero?: string | null; no_cno?: NoCno | null; compacto?: boolean; onconferido?: () => void;
  } = $props();

  let estado = $state<EstadoCno | null>(null);
  let relogio: ReturnType<typeof setInterval> | null = null;

  /** Acompanha o trabalho: a cada segundo enquanto roda; no fim, avisa a tela para recarregar. */
  async function ler() {
    try {
      const antes = estado?.progresso.ativo;
      estado = await chamar('obra_cno_estado', {});
      if (estado.progresso.ativo && !relogio) relogio = setInterval(ler, 1000);
      if (!estado.progresso.ativo && relogio) {
        clearInterval(relogio);
        relogio = null;
      }
      if (antes && !estado.progresso.ativo) onconferido?.();
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(ler);
  onDestroy(() => relogio && clearInterval(relogio));

  async function conferir() {
    try {
      estado = await chamar('obra_cno_conferir', {});
      relogio ??= setInterval(ler, 1000);
    } catch (e) {
      tratarErro(e);
    }
  }
  const parar = () => chamar('obra_cno_parar', {}).then((e) => (estado = e), tratarErro);
  const chave = $derived(chaveCno(no_cno));
</script>

{#if compacto}
  <span class="flex items-center gap-2 t-legenda text-texto-3" data-cno-compacto>
    {#if estado?.progresso.ativo}{estado.progresso.etapa}…
    {:else if estado?.conferido_em}CNO conferido em {dataHora(estado.conferido_em)}{/if}
    <button class="btn btn-sm" disabled={!!estado?.progresso.ativo || !estado?.obras_com_numero} onclick={conferir}
      title={estado?.obras_com_numero ? '' : 'Nenhuma obra tem o número do CNO'} data-conferir-cno>Conferir no CNO</button>
  </span>
{:else}
  <div class="t-cartao space-y-2" data-no-cno>
    <div class="flex flex-wrap items-center justify-between gap-2">
      <h2 class="font-semibold">Cadastro Nacional de Obras {#if numero}<span class="t-legenda font-normal text-texto-2">{cnoFormatado(numero)}</span>{/if}</h2>
      {#if chave}<Badge texto={SITUACAO_CNO[chave][0]} tom={SITUACAO_CNO[chave][1]} />{/if}
    </div>
    {#if !numero}
      <p class="t-legenda text-texto-3">Ponha o número do CNO na ficha da obra (abaixo) para o ERP conferir a situação dela na Receita.</p>
    {:else if no_cno?.achado}
      <p class="t-legenda text-texto-2">
        {#if no_cno.situacao_data}Desde {dataBr(no_cno.situacao_data)}.{/if}
        {#if no_cno.inicio} Início da obra em {dataBr(no_cno.inicio)}.{/if}
        {#if no_cno.responsavel} Responsável: {no_cno.responsavel}{no_cno.responsavel_cnpj ? ` (CNPJ ${cnpj(no_cno.responsavel_cnpj)})` : ''}.{/if}
      </p>
    {:else if no_cno?.achado === false}
      <p class="t-legenda text-perigo">Este número não está no cadastro da Receita. Confira o número na ficha da obra.</p>
    {:else}
      <p class="t-legenda text-texto-3">Ainda não conferido.</p>
    {/if}
    {#if estado?.progresso.ativo}
      <BarraProgresso p={estado.progresso} oncancelar={parar} />
    {:else}
      <div class="flex flex-wrap items-center justify-between gap-2 t-legenda text-texto-3">
        <span>{no_cno?.conferido_em ? `Conferido em ${dataHora(no_cno.conferido_em)}` : ''}{estado?.erro ? ` · A última tentativa falhou: ${estado.erro}` : ''}</span>
        <button class="btn btn-sm" disabled={!numero} onclick={conferir} data-conferir-cno>Conferir no CNO</button>
      </div>
    {/if}
  </div>
{/if}
