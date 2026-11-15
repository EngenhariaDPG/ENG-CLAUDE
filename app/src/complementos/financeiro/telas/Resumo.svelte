<script lang="ts">
  // O resumo: o saldo das contas, quantos atrasados cobrar hoje, o que venceu e o que vence em 30
  // dias (a receber e a pagar) e o fluxo de caixa de dois meses atrás a três à frente — realizado
  // no que passou, previsto daqui para frente (os atrasados entram no mês de hoje).
  import { onMount } from 'svelte';
  import type { MesFluxo, Painel } from '../gerado/api';
  import { moeda } from '$lib/formato';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Kpi from '$lib/ui/Kpi.svelte';
  import { chamar, contexto } from '../contexto';

  let { onabrir }: { onabrir: (aba: string) => void } = $props();

  let painel = $state<Painel | null>(null);
  let fluxo = $state<MesFluxo[]>([]);
  onMount(async () => {
    try {
      [painel, fluxo] = await Promise.all([chamar('fin_painel'), chamar('fin_fluxo', { meses: 6 })]);
    } catch (e) {
      contexto().tratarErro(e);
    }
  });
  const MESES = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez'];
  const mes = (iso: string) => `${MESES[Number(iso.slice(5, 7)) - 1]}/${iso.slice(2, 4)}`;
  const maior = $derived(Math.max(1, ...fluxo.map((m) => Math.abs(Number(m.saldo)))));
</script>

{#if !painel}
  <Carregando />
{:else}
  {#if painel.contas === 0}
    <div class="rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-[13px] text-alerta">
      Cadastre uma conta (banco ou caixa) com o saldo de hoje: é por ela que entram e saem os pagamentos.
      <button class="link ml-1" onclick={() => onabrir('contas')}>Cadastrar</button>
    </div>
  {/if}
  {#if painel.cobrar_hoje > 0}
    <div class="rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-[13px] text-alerta">
      {painel.cobrar_hoje === 1 ? '1 título atrasado precisa' : `${painel.cobrar_hoje} títulos atrasados precisam`} de contato de cobrança hoje.
      <button class="link ml-1" onclick={() => onabrir('cobranca')}>Cobrar</button>
    </div>
  {/if}
  <div class="grid grid-cols-2 gap-3 sm:grid-cols-5">
    <Kpi rotulo="Saldo das contas" valor={moeda(painel.saldo_contas)} tom={Number(painel.saldo_contas) < 0 ? 'perigo' : 'normal'} onclick={() => onabrir('contas')} />
    <Kpi rotulo="A receber vencido" valor={moeda(painel.receber_vencido)} tom={Number(painel.receber_vencido) > 0 ? 'alerta' : 'normal'} onclick={() => onabrir('receber')} />
    <Kpi rotulo="A receber 30 dias" valor={moeda(painel.receber_30)} onclick={() => onabrir('receber')} />
    <Kpi rotulo="A pagar vencido" valor={moeda(painel.pagar_vencido)} tom={Number(painel.pagar_vencido) > 0 ? 'perigo' : 'normal'} onclick={() => onabrir('pagar')} />
    <Kpi rotulo="A pagar 30 dias" valor={moeda(painel.pagar_30)} onclick={() => onabrir('pagar')} />
  </div>
  <section class="card">
    <div class="card-titulo">Fluxo de caixa</div>
    <div class="overflow-x-auto">
      <table class="tabela">
        <thead><tr><th>Mês</th><th class="text-right">Entrou</th><th class="text-right">Saiu</th><th class="text-right">Deve entrar</th><th class="text-right">Deve sair</th><th class="text-right">Saldo no fim</th><th class="w-40"></th></tr></thead>
        <tbody>
          {#each fluxo as m (m.mes)}
            <tr>
              <td class="font-medium">{mes(m.mes)}</td>
              <td class="num text-right text-ok">{Number(m.entradas) ? moeda(m.entradas) : ''}</td>
              <td class="num text-right text-perigo">{Number(m.saidas) ? moeda(m.saidas) : ''}</td>
              <td class="num text-right text-texto-2">{Number(m.entradas_previstas) ? moeda(m.entradas_previstas) : ''}</td>
              <td class="num text-right text-texto-2">{Number(m.saidas_previstas) ? moeda(m.saidas_previstas) : ''}</td>
              <td class="num text-right font-medium {Number(m.saldo) < 0 ? 'text-perigo' : ''}">{moeda(m.saldo)}</td>
              <td><div class="h-2 rounded-full {Number(m.saldo) < 0 ? 'bg-perigo' : 'bg-acento'}" style={`width: ${Math.round((Math.abs(Number(m.saldo)) / maior) * 100)}%`}></div></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
    <p class="px-4 py-2 text-[11px] text-texto-3">Realizado: as baixas. Previsto: o saldo dos títulos em aberto pelo vencimento (os atrasados contam no mês de hoje).</p>
  </section>
{/if}
