<script lang="ts">
  // A ficha do projeto (cliente, título, responsável, local, começo, entrega combinada, valor
  // previsto, calendário e escopo): a mesma no "Novo projeto" e no Resumo do projeto. Aberto pela
  // ficha do cliente, o cliente vem travado.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { DadosProjeto, ResumoParceiro } from '../../gerado/api';
  import Campo from '$lib/ui/Campo.svelte';

  let {
    dados = $bindable(),
    clienteTravado = false,
    erros = {},
  }: { dados: DadosProjeto; clienteTravado?: boolean; erros?: Record<string, string> } = $props();
  let clientes = $state<ResumoParceiro[]>([]);

  onMount(async () => {
    try {
      clientes = await chamar('parceiro_listar', { papel: 'cliente' });
    } catch (e) {
      tratarErro(e);
    }
  });
</script>

<div class="grid gap-3 sm:grid-cols-2">
  <Campo rotulo="Cliente" obrigatorio erro={erros.parceiro_id}>
    <select class="input" disabled={clienteTravado} value={dados.parceiro_id ? String(dados.parceiro_id) : ''} onchange={(e) => (dados.parceiro_id = Number(e.currentTarget.value))}>
      <option value="">— escolha —</option>
      {#each clientes as c (c.id)}<option value={String(c.id)}>{c.nome_fantasia || c.nome}</option>{/each}
    </select>
  </Campo>
  <Campo rotulo="Título" obrigatorio erro={erros.titulo}>
    <input class="input" bind:value={dados.titulo} maxlength="200" placeholder="Ex.: Inspeção NR-13 da caldeira 2" />
  </Campo>
  <Campo rotulo="Responsável"><input class="input" bind:value={dados.responsavel} maxlength="120" /></Campo>
  <Campo rotulo="Local" dica="Endereço da obra ou unidade do cliente"><input class="input" bind:value={dados.local} maxlength="200" /></Campo>
  <Campo rotulo="Começo" dica="O cronograma parte daqui"><input class="input" type="date" bind:value={dados.inicio} /></Campo>
  <Campo rotulo="Entrega combinada" erro={erros.entrega_prevista}><input class="input" type="date" bind:value={dados.entrega_prevista} /></Campo>
  <Campo rotulo="Valor previsto (R$)" erro={erros.valor_previsto} dica="O orçado, para comparar com o resultado">
    <input class="input num" inputmode="decimal" value={dados.valor_previsto ?? ''} oninput={(e) => (dados.valor_previsto = e.currentTarget.value.replace(',', '.') || null)} />
  </Campo>
  <Campo rotulo="Calendário do cronograma">
    <select class="input" bind:value={dados.calendario}>
      <option value="uteis">Dias úteis (segunda a sexta)</option>
      <option value="corridos">Dias corridos</option>
    </select>
  </Campo>
  <Campo rotulo="Escopo" classe="sm:col-span-2"><textarea class="input" rows="3" bind:value={dados.descricao}></textarea></Campo>
  <Campo rotulo="Observações" classe="sm:col-span-2"><textarea class="input" rows="2" bind:value={dados.observacoes}></textarea></Campo>
</div>
