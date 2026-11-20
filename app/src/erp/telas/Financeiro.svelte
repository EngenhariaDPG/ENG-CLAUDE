<script lang="ts">
  // O menu Financeiro (ADR 0041). Com o complemento Financeiro ligado, manda o que cobrar e monta as
  // telas dele aqui dentro: o módulo vem do pacote assinado (`complemento_tela`), é carregado como
  // código e recebe o contexto do ERP (chamar os comandos, avisos, navegação). Sem o complemento (ou
  // com o pacote recusado), mostra o que está a faturar no ERP e o convite para instalar.
  // 1.5 (F3-R12): `pagina = 'cadastros'` monta só as contas e o plano de contas, para as Configurações;
  // o contexto avisa o complemento (`configuracoes: true`) de que elas moram lá.
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { Origem, SituacaoComplemento } from '../gerado/api';
  import { chamarCru } from '$lib/canal';
  import { data as dataBr, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';

  let { pagina }: { pagina?: 'cadastros' } = $props();
  let situacao = $state<SituacaoComplemento | null>(null);
  let aFaturar = $state<Origem[] | null>(null);
  let alvo = $state<HTMLDivElement | undefined>();
  let montado = $state(false);
  let desmontar: (() => void) | null = null;

  /** O que as telas do complemento recebem do ERP. */
  const contexto = {
    chamar: (cmd: string, args?: Record<string, unknown>) => chamarCru(cmd, args ?? {}),
    tratarErro,
    ok: (m: string) => toast.ok(m),
    ir: (caminho: string) => ir(caminho),
    configuracoes: true,
  };

  /** Carrega as telas do pacote e monta (o CSS entra uma vez na página). */
  async function montar() {
    const tela = await chamar('complemento_tela');
    if (tela.css && !document.getElementById('complemento-financeiro-css')) {
      const estilo = document.createElement('style');
      estilo.id = 'complemento-financeiro-css';
      estilo.textContent = tela.css;
      document.head.append(estilo);
    }
    const url = URL.createObjectURL(new Blob([tela.js], { type: 'text/javascript' }));
    try {
      const m = await import(/* @vite-ignore */ url);
      if (!alvo) return;
      desmontar = m.montar(alvo, contexto, pagina);
      montado = true;
    } finally {
      URL.revokeObjectURL(url);
    }
  }

  async function carregar() {
    try {
      situacao = await chamar('complemento_status');
      if (situacao.ligado && situacao.telas) {
        if (!pagina) await chamar('financeiro_sincronizar').catch(() => {});
        await montar();
      } else if (!pagina) {
        aFaturar = await chamar('financeiro_a_faturar');
      }
    } catch (e) {
      tratarErro(e);
    }
  }
  async function tentarDeNovo() {
    const s = await executar('complemento_ligar', {});
    if (s?.ligado) carregar();
    else if (s) situacao = s;
  }
  onMount(carregar);
  onDestroy(() => desmontar?.());
  const total = $derived((aFaturar ?? []).reduce((s, o) => s + Number(o.valor), 0));
</script>

{#if !situacao}
  <Carregando />
{/if}
<div bind:this={alvo}></div>
{#if pagina && situacao && !montado && (!situacao.ligado || !situacao.telas)}
  <p class="text-[13px] text-texto-3">O complemento Financeiro não está ligado.</p>
{:else if situacao && !montado && (!situacao.ligado || !situacao.telas)}
  <div class="w-full space-y-3 px-6 py-5">
    <h1 class="text-lg font-semibold">Financeiro</h1>
    <section class="card p-4 text-[13px]">
      {#if situacao.instalado && situacao.erro}
        <p class="text-perigo">O complemento Financeiro está instalado mas não ligou: {situacao.erro}</p>
        <button class="btn btn-sm mt-2" onclick={tentarDeNovo}>Tentar de novo</button>
      {:else}
        <p><b>Contas a receber e a pagar, baixas, bancos e fluxo de caixa</b> ficam no complemento <b>Eng ERP Financeiro</b>, instalado à parte (muda com a lei sem mexer no ERP).</p>
        <p class="mt-1 text-texto-2">Instale o "Eng ERP Financeiro" e clique em "Procurar de novo" (ou abra o ERP outra vez). Enquanto isso, o que está a faturar fica aqui.</p>
        <button class="btn btn-sm mt-2" onclick={tentarDeNovo}>Procurar de novo</button>
      {/if}
    </section>
    <section class="card">
      <div class="card-titulo">A faturar{#if total > 0}<span class="ml-auto font-normal text-texto-2">{moeda(total)}</span>{/if}</div>
      {#if !aFaturar}
        <Carregando />
      {:else if !aFaturar.length}
        <Vazio titulo="Nada a faturar" texto="As parcelas dos contratos ativos e as OS concluídas com valor aparecem aqui." />
      {:else}
        <table class="tabela">
          <thead><tr><th>Vencimento</th><th>De</th><th>Cliente</th><th>O quê</th><th class="text-right">Valor</th></tr></thead>
          <tbody>
            {#each aFaturar as o (o.chave)}
              <tr>
                <td class="text-[12px] whitespace-nowrap">{dataBr(o.vencimento)}</td>
                <td class="font-mono text-[12px]">{o.referencia}</td>
                <td class="text-[12px]">{o.cliente.nome}</td>
                <td>{o.descricao}</td>
                <td class="num text-right">{moeda(o.valor)}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {/if}
    </section>
  </div>
{/if}
