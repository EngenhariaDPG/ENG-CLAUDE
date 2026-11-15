<script lang="ts">
  // A conciliação bancária: escolhe a conta, importa o extrato OFX do banco e resolve cada lançamento
  // com um clique — dar baixa no título sugerido, ligar a uma baixa já lançada, lançar um título novo
  // já pago (a tarifa do banco) ou pôr de lado com o motivo. Importar de novo não repete nada; o
  // saldo do programa fica lado a lado com o do banco. Desfazer volta o lançamento a pendente.
  import { onMount } from 'svelte';
  import type { Categoria, Conciliacao, Conta, ItemExtrato } from '../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, moeda } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { base64 } from '../comum';
  import { chamar, contexto, executar, tratar } from '../contexto';
  import MotivoForm from './MotivoForm.svelte';

  let { onabrir }: { onabrir: (aba: string) => void } = $props();

  let contas = $state<Conta[] | null>(null);
  let conta = $state<number | null>(null);
  let c = $state<Conciliacao | null>(null);
  let categorias = $state<Categoria[]>([]);
  let novo = $state<{ item: ItemExtrato; pessoa: string; descricao: string; categoria_id: number | null } | null>(null);
  let ignorar = $state<number | null>(null);
  let arquivo: HTMLInputElement | undefined = $state();
  let importando = $state(false);

  onMount(async () => {
    try {
      [contas, categorias] = await Promise.all([chamar('fin_contas'), chamar('fin_categorias')]);
      conta = contas.find((x) => x.padrao)?.id ?? contas[0]?.id ?? null;
    } catch (e) {
      contexto().tratarErro(e);
    }
  });
  $effect(() => {
    if (conta !== null) void carregar(conta);
  });
  async function carregar(id: number) {
    try {
      c = await chamar('fin_conciliacao', { conta_id: id });
    } catch (e) {
      contexto().tratarErro(e);
    }
  }
  async function importar() {
    const f = arquivo?.files?.[0];
    if (!f || conta === null) return;
    importando = true;
    const r = await executar('fin_ofx_importar', { conta_id: conta, arquivo: f.name, conteudo: await base64(f) });
    importando = false;
    if (arquivo) arquivo.value = '';
    if (!r) return;
    contexto().ok(`${r.novos} lançamento(s) novo(s)${r.repetidos ? `; ${r.repetidos} já importado(s)` : ''}`);
    await carregar(conta);
  }
  async function resolver(p: Promise<Conciliacao | null>, aviso: string) {
    const r = await p;
    if (r) {
      c = r;
      contexto().ok(aviso);
    }
  }
  const form = new Formulario(async () => {
    if (!novo) return;
    c = await chamar('fin_conciliar_novo', {
      item_id: novo.item.id,
      novo: { pessoa: novo.pessoa || null, descricao: novo.descricao || null, categoria_id: novo.categoria_id },
    });
    contexto().ok('Lançado e conciliado');
    novo = null;
  }, tratar);
  const diferenca = $derived(c && c.saldo_extrato !== null ? Number(c.conta.saldo) - Number(c.saldo_extrato) : null);
  const lado = (v: string) => (Number(v) > 0 ? 'text-ok' : 'text-perigo');
</script>

{#if !contas}
  <Carregando />
{:else if contas.length === 0}
  <div class="card px-4 py-6 text-center text-[13px] text-texto-2">
    Cadastre a conta do banco antes de importar o extrato. <button class="link" onclick={() => onabrir('contas')}>Cadastrar</button>
  </div>
{:else}
  <div class="flex flex-wrap items-end gap-3">
    <label class="flex flex-col gap-1 text-[12px] text-texto-2">Conta
      <select class="input w-64" value={conta === null ? '' : String(conta)} onchange={(e) => (conta = Number(e.currentTarget.value))}>
        {#each contas as x (x.id)}<option value={String(x.id)}>{x.nome}</option>{/each}
      </select>
    </label>
    <input bind:this={arquivo} type="file" accept=".ofx,.OFX" class="hidden" onchange={importar} aria-label="Arquivo OFX" />
    <button class="btn btn-primario" disabled={importando} onclick={() => arquivo?.click()}>{importando ? 'Importando…' : 'Importar extrato OFX'}</button>
    <span class="text-[11px] text-texto-3">No banco, exporte o extrato no formato OFX (ou "Money").</span>
  </div>
  {#if c}
    <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
      <div class="card px-4 py-3"><div class="rotulo">Saldo no programa</div><div class="num text-lg font-semibold">{moeda(c.conta.saldo)}</div></div>
      <div class="card px-4 py-3"><div class="rotulo">Saldo do banco{c.extrato_ate ? ` em ${dataBr(c.extrato_ate)}` : ''}</div><div class="num text-lg font-semibold">{c.saldo_extrato !== null ? moeda(c.saldo_extrato) : '—'}</div></div>
      <div class="card px-4 py-3"><div class="rotulo">Diferença</div><div class="num text-lg font-semibold {diferenca ? 'text-alerta' : 'text-ok'}">{diferenca === null ? '—' : moeda(diferenca)}</div></div>
      <div class="card px-4 py-3"><div class="rotulo">Pendentes</div><div class="num text-lg font-semibold">{c.pendentes.length}</div></div>
    </div>
    <section class="card">
      <div class="card-titulo">Para conciliar</div>
      <table class="tabela">
        <thead><tr><th>Dia</th><th>No extrato</th><th class="text-right">Valor</th><th>O que é</th></tr></thead>
        <tbody>
          {#each c.pendentes as p (p.item.id)}
            <tr>
              <td class="text-[12px] whitespace-nowrap">{dataBr(p.item.data)}</td>
              <td class="text-[12px]">{p.item.descricao}</td>
              <td class="num text-right font-medium {lado(p.item.valor)}">{moeda(p.item.valor)}</td>
              <td class="space-y-1 text-[12px]">
                {#each p.titulos as t (t.id)}
                  <button class="btn btn-ok btn-sm mr-1" onclick={() => resolver(executar('fin_conciliar_titulo', { item_id: p.item.id, titulo_id: t.id }), `Baixa dada em ${t.codigo}`)}>
                    {Number(p.item.valor) > 0 ? 'Receber' : 'Pagar'} {t.codigo} · {t.pessoa} · {moeda(t.saldo)}
                  </button>
                {/each}
                {#each p.baixas as b (b.id)}
                  <button class="btn btn-sm mr-1" onclick={() => resolver(executar('fin_conciliar_baixa', { item_id: p.item.id, baixa_id: b.id }), 'Conciliado')}>
                    É a baixa de {dataBr(b.data)} em {b.codigo}
                  </button>
                {/each}
                <button class="btn btn-sm mr-1" onclick={() => (novo = { item: p.item, pessoa: '', descricao: p.item.descricao, categoria_id: null })}>Lançar novo</button>
                <button class="btn btn-fantasma btn-sm" onclick={() => (ignorar = p.item.id)}>Pôr de lado</button>
              </td>
            </tr>
          {:else}
            <tr><td colspan="4" class="py-4 text-center text-[13px] text-texto-3">Nada a conciliar. Importe o extrato do banco.</td></tr>
          {/each}
        </tbody>
      </table>
    </section>
    {#if c.resolvidos.length}
      <section class="card">
        <div class="card-titulo">Resolvidos</div>
        <table class="tabela">
          <tbody>
            {#each c.resolvidos as r (r.id)}
              <tr class="text-texto-2">
                <td class="text-[12px] whitespace-nowrap">{dataBr(r.data)}</td>
                <td class="text-[12px]">{r.descricao}</td>
                <td class="num text-right {lado(r.valor)}">{moeda(r.valor)}</td>
                <td class="text-[12px]">{r.titulo_codigo ? `Conciliado com ${r.titulo_codigo}` : `Posto de lado: ${r.ignorado_motivo ?? ''}`}</td>
                <td class="text-right"><button class="btn btn-fantasma btn-sm" onclick={() => resolver(executar('fin_extrato_desfazer', { item_id: r.id }), 'Voltou a pendente')}>Desfazer</button></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </section>
    {/if}
  {/if}
{/if}

{#if novo}
  <FormModal bind:aberto={() => novo !== null, (v) => { if (!v) novo = null; }} titulo={Number(novo.item.valor) > 0 ? 'Receita nova, já recebida' : 'Despesa nova, já paga'} {form} largura="max-w-lg">
    <p class="inteiro text-[12px] text-texto-2">{dataBr(novo.item.data)} · {moeda(novo.item.valor)} · {novo.item.descricao}</p>
    <Campo rotulo={Number(novo.item.valor) > 0 ? 'De quem' : 'Para quem'}><input class="input" bind:value={novo.pessoa} placeholder="vazio = a descrição do banco" /></Campo>
    <Campo rotulo="Categoria">
      <select class="input" value={novo.categoria_id ? String(novo.categoria_id) : ''} onchange={(e) => novo && (novo.categoria_id = e.currentTarget.value ? Number(e.currentTarget.value) : null)}>
        <option value="">—</option>
        {#each categorias.filter((x) => x.tipo === (Number(novo?.item.valor) > 0 ? 'receita' : 'despesa')) as x (x.id)}<option value={String(x.id)}>{x.nome}</option>{/each}
      </select>
    </Campo>
    <Campo rotulo="Descrição" classe="inteiro"><input class="input" bind:value={novo.descricao} /></Campo>
  </FormModal>
{/if}
<MotivoForm bind:aberto={() => ignorar !== null, (v) => { if (!v) ignorar = null; }} titulo="Pôr de lado" rotulo="Pôr de lado"
  onconfirmar={async (motivo) => { c = await chamar('fin_extrato_ignorar', { item_id: ignorar!, motivo: { motivo, em: null } }); contexto().ok('Posto de lado'); }} />
