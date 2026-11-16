<script lang="ts">
  // O financeiro do projeto (1.2 + Financeiro 1.3): o contratado (parcelas dos contratos e OS avulsas),
  // o que já venceu, o recebido, o custo das OS (horas e materiais), as despesas lançadas no projeto e
  // o resultado com a margem, comparado ao valor previsto. Com o Financeiro, a lista dos títulos do
  // projeto e "Lançar despesa" / "Lançar receita" (o título já nasce no projeto).
  import { chamar, tratarErro } from '../../api';
  import type { ProjetoCompleto, ResultadoProjeto } from '../../gerado/api';
  import { chamarCru, paraErro } from '$lib/canal';
  import { data as dataBr, hojeISO, moeda } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Modal from '$lib/ui/Modal.svelte';

  let { projeto }: { projeto: ProjetoCompleto } = $props();
  let r = $state<ResultadoProjeto | null>(null);
  let ligado = $state(false);
  let lancar = $state<'pagar' | 'receber' | null>(null);
  let categorias = $state<{ id: number; nome: string; tipo: string }[]>([]);
  let novo = $state({ pessoa: '', descricao: '', vencimento: hojeISO(), valor: '', categoria_id: null as number | null });
  let erros = $state<Record<string, string>>({});

  async function carregar() {
    try {
      [r, ligado] = await Promise.all([
        chamar('resultado_projeto', { id: projeto.resumo.id }),
        chamar('complemento_status').then((s) => s.ligado).catch(() => false),
      ]);
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void projeto.resumo.id;
    carregar();
  });

  async function abrir(tipo: 'pagar' | 'receber') {
    novo = { pessoa: tipo === 'receber' ? projeto.resumo.parceiro_nome : '', descricao: '', vencimento: hojeISO(), valor: '', categoria_id: null };
    erros = {};
    lancar = tipo;
    try {
      const l = (await chamarCru('fin_categorias', {})) as { id: number; nome: string; tipo: string }[];
      categorias = l.filter((c) => c.tipo === (tipo === 'receber' ? 'receita' : 'despesa'));
    } catch {
      categorias = [];
    }
  }
  async function salvarTitulo() {
    if (!lancar) return;
    erros = {};
    const p = projeto.resumo;
    try {
      await chamarCru('fin_titulo_salvar', {
        dados: { tipo: lancar, ...novo, valor: novo.valor.replace(',', '.'), projeto_id: p.id, projeto: `${p.codigo} · ${p.dados.titulo}` },
      });
      toast.ok(lancar === 'pagar' ? 'Despesa lançada no projeto' : 'Receita lançada no projeto');
      lancar = null;
      carregar();
    } catch (e) {
      const err = paraErro(e);
      if (err.campo) erros = { [err.campo]: err.message };
      toast.erro(err.message);
    }
  }
  const cards = $derived(r ? [
    ['Contratado', r.contratado, r.valor_previsto ? `previsto ${moeda(r.valor_previsto)}` : 'contratos e OS avulsas'],
    ['Já venceu', r.faturado, 'parcelas e OS a faturar'],
    ['Recebido', r.recebido, r.recebido === null ? 'com o Financeiro' : ''],
    ['Custo das OS', r.custo_os, `${r.horas} h em ${r.os_total} OS`],
    ['Despesas', r.despesas, r.despesas === null ? 'com o Financeiro' : `pagas ${moeda(r.despesas_pagas ?? '0')}`],
    ['Resultado', r.resultado, r.margem !== null ? `margem ${r.margem}%` : ''],
  ] as [string, string | null, string][] : []);
</script>

{#if !r}
  <Carregando />
{:else}
  <div class="grid gap-3 sm:grid-cols-3 lg:grid-cols-6">
    {#each cards as [rotulo, valor, sub] (rotulo)}
      <div class="card px-4 py-3">
        <div class="text-[11px] text-texto-3 uppercase">{rotulo}</div>
        <div class="num text-[18px] font-semibold {rotulo === 'Resultado' && valor && Number(valor) < 0 ? 'text-perigo' : ''}">{valor === null ? '—' : moeda(valor)}</div>
        <div class="text-[11px] text-texto-3">{sub}</div>
      </div>
    {/each}
  </div>
  <section class="card mt-4">
    <div class="card-titulo">
      Contas do projeto no Financeiro
      {#if ligado && !projeto.resumo.arquivado}
        <div class="ml-auto flex gap-1.5 font-normal">
          <button class="btn btn-sm" onclick={() => abrir('pagar')}>Lançar despesa</button>
          <button class="btn btn-sm" onclick={() => abrir('receber')}>Lançar receita</button>
        </div>
      {/if}
    </div>
    {#if !ligado}
      <p class="px-4 py-4 text-[13px] text-texto-3">Com o complemento Eng ERP Financeiro, aqui aparecem as contas a receber e a pagar do projeto e dá para lançar as despesas dele (material, terceiro, deslocamento, taxa da ART).</p>
    {:else}
      <table class="tabela">
        <tbody>
          {#each r.financeiro?.titulos ?? [] as t (t.id)}
            <tr>
              <td class="font-mono text-[12px] whitespace-nowrap">{t.codigo}</td>
              <td>{t.descricao}<div class="text-[11px] text-texto-3">{t.pessoa}{t.origem ? ' · veio do ERP' : ' · lançado no projeto'}</div></td>
              <td class="text-[12px] whitespace-nowrap">{dataBr(t.vencimento)}</td>
              <td class="num text-right {t.tipo === 'pagar' ? 'text-perigo' : ''}">{t.tipo === 'pagar' ? '−' : ''}{moeda(t.valor)}</td>
              <td><Badge texto={t.status} tom={t.status === 'pago' ? 'verde' : t.status === 'parcial' ? 'amarelo' : 'cinza'} /></td>
            </tr>
          {:else}
            <tr><td class="py-4 text-center text-[13px] text-texto-3">Nenhuma conta ainda. As parcelas dos contratos ativos e as OS concluídas com valor entram sozinhas.</td></tr>
          {/each}
        </tbody>
      </table>
    {/if}
  </section>
{/if}

<Modal bind:aberto={() => lancar !== null, (v) => { if (!v) lancar = null; }} titulo={lancar === 'pagar' ? 'Lançar despesa no projeto' : 'Lançar receita no projeto'} largura="max-w-xl" onenviar={salvarTitulo}>
  <div class="grid gap-3 sm:grid-cols-2">
    <Campo rotulo={lancar === 'pagar' ? 'Fornecedor' : 'Cliente'} obrigatorio erro={erros.pessoa}><input class="input" bind:value={novo.pessoa} /></Campo>
    <Campo rotulo="O que é" obrigatorio erro={erros.descricao}><input class="input" bind:value={novo.descricao} placeholder={lancar === 'pagar' ? 'Ex.: ensaio de líquido penetrante' : ''} /></Campo>
    <Campo rotulo="Vencimento" obrigatorio erro={erros.vencimento}><input class="input" type="date" bind:value={novo.vencimento} /></Campo>
    <Campo rotulo="Valor (R$)" obrigatorio erro={erros.valor}><input class="input num" inputmode="decimal" bind:value={novo.valor} /></Campo>
    <Campo rotulo="Categoria" classe="sm:col-span-2">
      <select class="input" bind:value={novo.categoria_id}>
        <option value={null}>— sem categoria —</option>
        {#each categorias as c (c.id)}<option value={c.id}>{c.nome}</option>{/each}
      </select>
    </Campo>
  </div>
  {#snippet rodape()}
    <button class="btn" onclick={() => (lancar = null)}>Cancelar</button>
    <button class="btn btn-primario" onclick={salvarTitulo}>Lançar</button>
  {/snippet}
</Modal>
