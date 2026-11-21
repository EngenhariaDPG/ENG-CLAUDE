<script lang="ts">
  // Passo "Custo da hora" do assistente da primeira abertura (F7-R05): quanto o mês custa e quantas
  // horas você vende. Vira o custo da hora padrão, que entra nas horas dos serviços novos. Se já existe
  // um custo da hora, o passo só mostra e segue.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { CustoHora } from '../../gerado/api';
  import { moeda, paraDecimal } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import CampoValor from '$lib/ui/CampoValor.svelte';

  let existentes = $state<CustoHora[] | null>(null);
  let custo = $state<string | null>(null);
  let horas = $state<string | null>('120');
  let erro = $state('');

  onMount(async () => {
    try {
      existentes = await chamar('custo_hora_listar');
    } catch (e) {
      tratarErro(e);
    }
  });

  /** A hora pela conta (o mês ÷ as horas vendidas), para mostrar antes de gravar. */
  const hora = $derived.by(() => {
    const c = Number(paraDecimal(custo ?? '') ?? 0);
    const h = Number(paraDecimal(horas ?? '') ?? 0);
    return c > 0 && h > 0 ? c / h : 0;
  });

  /** Grava a hora própria como padrão; sem nada preenchido e já com um custo, só segue. */
  export async function salvar(): Promise<boolean> {
    if (existentes?.length && !custo) return true;
    if (!hora) {
      erro = 'Preencha quanto o mês custa e as horas que você vende.';
      return false;
    }
    erro = '';
    try {
      await chamar('custo_hora_salvar', {
        dados: { nome: 'Minha hora', tipo: 'proprio', custo_mensal: paraDecimal(custo ?? ''), horas_mes: paraDecimal(horas ?? ''), valor_hora: null, padrao: true, observacao: null },
      });
      return true;
    } catch (e) {
      tratarErro(e);
      return false;
    }
  }
</script>

{#if existentes?.length}
  <p class="mb-3 t-texto">Já há {existentes.length === 1 ? 'um custo da hora' : `${existentes.length} custos da hora`}: {existentes.map((c) => c.dados.nome).join(', ')}. Preencha abaixo só se quiser outro.</p>
{/if}
<div class="grid grid-cols-2 gap-x-4 gap-y-3">
  <Campo rotulo="Quanto o mês custa" dica="pró-labore, aluguel, carro, contador, programas" erro={erro || undefined}><CampoValor bind:valor={custo} /></Campo>
  <Campo rotulo="Horas que você vende por mês" dica="sem deslocamento, proposta e administração"><input class="input" inputmode="numeric" bind:value={horas} /></Campo>
</div>
<p class="mt-4 t-cartao" data-hora>Sua hora: <b class="num">{hora ? moeda(hora) : '—'}</b></p>
