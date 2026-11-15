<script lang="ts">
  // A receber ou a pagar: a lista pelo vencimento (abertos, vencidos, pagos, cancelados), com busca.
  // Clicar abre o título (baixas, editar, cancelar); "Novo" lança um à mão. Os que vêm do ERP
  // (parcelas e OS) chegam sozinhos, com a referência do contrato ou da OS.
  import { untrack } from 'svelte';
  import type { Titulo } from '../gerado/api';
  import { data as dataBr, hojeISO, moeda } from '$lib/formato';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { STATUS, saldo } from '../comum';
  import { chamar, contexto } from '../contexto';
  import TituloDetalhe from './TituloDetalhe.svelte';
  import TituloForm from './TituloForm.svelte';

  let { tipo }: { tipo: 'receber' | 'pagar' } = $props();

  let lista = $state<Titulo[] | null>(null);
  let status = $state('abertos');
  let busca = $state('');
  let aberto = $state<number | null>(null);
  let novo = $state(false);
  let espera: ReturnType<typeof setTimeout> | undefined;
  const hoje = hojeISO();

  async function carregar() {
    try {
      lista = await chamar('fin_titulos', { tipo, status, busca });
    } catch (e) {
      contexto().tratarErro(e);
    }
  }
  $effect(() => {
    void status;
    untrack(carregar);
  });
  const abas = [
    { id: 'abertos', rotulo: 'Em aberto' }, { id: 'vencidos', rotulo: 'Vencidos' }, { id: 'pago', rotulo: 'Pagos' },
    { id: 'cancelado', rotulo: 'Cancelados' }, { id: '', rotulo: 'Todos' },
  ];
  const total = $derived((lista ?? []).reduce((s, t) => s + saldo(t), 0));
</script>

<div class="flex flex-wrap items-end gap-3">
  <Abas {abas} bind:atual={status} />
  <div class="ml-auto flex items-center gap-2 pb-1">
    {#if total > 0}<span class="text-[12px] text-texto-2">Saldo: <b class="num">{moeda(total)}</b></span>{/if}
    <input class="input w-80" placeholder="Buscar pessoa, descrição ou código" bind:value={busca} oninput={() => { clearTimeout(espera); espera = setTimeout(carregar, 300); }} />
    <button class="btn btn-primario" onclick={() => (novo = true)}>{tipo === 'receber' ? 'Nova conta a receber' : 'Nova conta a pagar'}</button>
  </div>
</div>
<section class="card">
  {#if !lista}
    <Carregando />
  {:else if !lista.length}
    <Vazio titulo="Nada aqui" texto={tipo === 'receber' ? 'As parcelas dos contratos e as OS a faturar do ERP aparecem sozinhas.' : 'Lance as contas a pagar ou cadastre as despesas fixas.'} />
  {:else}
    <div class="overflow-x-auto">
      <table class="tabela">
        <thead><tr><th>Vencimento</th><th>Código</th><th>{tipo === 'receber' ? 'Cliente' : 'Fornecedor'}</th><th>Descrição</th><th class="text-right">Valor</th><th class="text-right">Falta</th><th>Status</th></tr></thead>
        <tbody>
          {#each lista as t (t.id)}
            {@const vencido = (t.status === 'aberto' || t.status === 'parcial') && t.vencimento < hoje}
            <tr class="clicavel" onclick={() => (aberto = t.id)}>
              <td class="text-[12px] whitespace-nowrap {vencido ? 'text-alerta' : ''}">{dataBr(t.vencimento)}</td>
              <td class="font-mono text-[12px] whitespace-nowrap">{t.codigo}</td>
              <td class="text-[12px]">{t.pessoa}</td>
              <td>{t.descricao}{#if t.referencia}<span class="ml-1 text-[11px] text-texto-3">{t.referencia}</span>{/if}</td>
              <td class="num text-right">{moeda(t.valor)}</td>
              <td class="num text-right">{saldo(t) ? moeda(saldo(t)) : ''}</td>
              <td class="whitespace-nowrap"><Badge texto={STATUS[t.status][0]} tom={STATUS[t.status][1]} />{#if vencido}<Badge texto="vencido" tom="amarelo" />{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</section>

<TituloForm bind:aberto={novo} {tipo} titulo={null} onsalvo={() => carregar()} />
<TituloDetalhe bind:id={aberto} onmudou={carregar} />
