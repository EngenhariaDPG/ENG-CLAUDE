<script lang="ts">
  // A receber ou a pagar: a lista pelo vencimento (abertos, vencidos, pagos, cancelados), com busca.
  // Clicar abre o título (baixas, editar, cancelar); "Novo" lança um à mão. Os que vêm do ERP
  // (parcelas e OS) chegam sozinhos, com a referência do contrato ou da OS. No molde de lista
  // (embutida na aba) desde a 1.5 [F6-R02]: as abas filtram aqui, com a contagem.
  import { onMount } from 'svelte';
  import type { Titulo } from '../gerado/api';
  import { data as dataBr, hojeISO, moeda } from '$lib/formato';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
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
  const hoje = hojeISO();

  async function carregar() {
    try {
      lista = await chamar('fin_titulos', { tipo, status: '', busca });
    } catch (e) {
      contexto().tratarErro(e);
    }
  }
  onMount(carregar);
  /** As abas como o servidor entende: "em aberto" = aberto ou parcial; "vencidos" = em aberto antes de hoje. */
  const naAba = (t: Titulo, aba: string) => {
    const emAberto = t.status === 'aberto' || t.status === 'parcial';
    if (aba === 'abertos') return emAberto;
    if (aba === 'vencidos') return emAberto && t.vencimento < hoje;
    return !aba || t.status === aba;
  };
  const ROTULOS: [string, string][] = [['abertos', 'Em aberto'], ['vencidos', 'Vencidos'], ['pago', 'Pagos'], ['cancelado', 'Cancelados'], ['', 'Todos']];
  const abas = $derived(ROTULOS.map(([id, rotulo]) => ({ id, rotulo, contagem: (lista ?? []).filter((t) => naAba(t, id)).length })));
  const vistos = $derived((lista ?? []).filter((t) => naAba(t, status)));
  const total = $derived(vistos.reduce((s, t) => s + saldo(t), 0));
</script>

<MoldeLista embutida titulo={tipo === 'receber' ? 'A receber' : 'A pagar'}
  explicacao={tipo === 'receber' ? 'O que os clientes devem, pelo vencimento; as parcelas dos contratos e as OS chegam do ERP. A linha abre a conta.' : 'O que a empresa deve, pelo vencimento; as despesas fixas entram sozinhas. A linha abre a conta.'}
  bind:busca dicaBusca="Buscar pessoa, descrição ou código" onbuscar={carregar} {abas} bind:aba={status}>
  {#snippet acao()}<button class="btn btn-primario" onclick={() => (novo = true)}>{tipo === 'receber' ? 'Nova conta a receber' : 'Nova conta a pagar'}</button>{/snippet}
  {#snippet resumo()}{#if total > 0}Saldo: <b class="num">{moeda(total)}</b>{/if}{/snippet}
  {#if !lista}
    <Carregando />
  {:else if !vistos.length}
    <Vazio titulo="Nada aqui" texto={tipo === 'receber' ? 'As parcelas dos contratos e as OS a faturar do ERP aparecem sozinhas.' : 'Lance as contas a pagar ou cadastre as despesas fixas.'} />
  {:else}
    <div class="overflow-x-auto">
      <table class="tabela">
        <thead><tr><th>Vencimento</th><th>Código</th><th>{tipo === 'receber' ? 'Cliente' : 'Fornecedor'}</th><th>Descrição</th><th class="text-right">Valor</th><th class="text-right">Falta</th><th>Status</th></tr></thead>
        <tbody>
          {#each vistos as t (t.id)}
            {@const vencido = (t.status === 'aberto' || t.status === 'parcial') && t.vencimento < hoje}
            <tr class="clicavel" onclick={() => (aberto = t.id)}>
              <td class="t-legenda whitespace-nowrap {vencido ? 'text-alerta' : ''}">{dataBr(t.vencimento)}</td>
              <td class="font-mono t-legenda whitespace-nowrap">{t.codigo}</td>
              <td class="t-legenda">{t.pessoa}</td>
              <td>{t.descricao}{#if t.referencia}<span class="ml-1 t-legenda text-texto-3">{t.referencia}</span>{/if}</td>
              <td class="num text-right">{moeda(t.valor)}</td>
              <td class="num text-right">{saldo(t) ? moeda(saldo(t)) : ''}</td>
              <td class="whitespace-nowrap"><Badge texto={STATUS[t.status][0]} tom={STATUS[t.status][1]} />{#if vencido}<Badge texto="vencido" tom="amarelo" />{/if}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</MoldeLista>

<TituloForm bind:aberto={novo} {tipo} titulo={null} onsalvo={() => carregar()} />
<TituloDetalhe bind:id={aberto} onmudou={carregar} />
