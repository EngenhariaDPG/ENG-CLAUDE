<script lang="ts">
  // Um título aberto: os dados, o que falta, as baixas (com estorno) e as ações (dar baixa, editar,
  // cancelar). Fecha com Esc; a lista recarrega quando algo muda.
  import type { TituloCompleto } from '../gerado/api';
  import { data as dataBr, moeda } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import { FORMAS, STATUS } from '../comum';
  import { chamar, contexto } from '../contexto';
  import BaixaForm from './BaixaForm.svelte';
  import MotivoForm from './MotivoForm.svelte';
  import TituloForm from './TituloForm.svelte';

  let { id = $bindable(), onmudou }: { id: number | null; onmudou: () => void } = $props();

  let t = $state<TituloCompleto | null>(null);
  let baixar = $state(false);
  let editar = $state(false);
  let cancelar = $state(false);
  let estornar = $state<number | null>(null);

  async function carregar() {
    if (id === null) return;
    try {
      t = await chamar('fin_titulo_ver', { id });
    } catch (e) {
      contexto().tratarErro(e);
    }
  }
  $effect(() => {
    if (id !== null) carregar();
    else t = null;
  });
  function mudou(r: TituloCompleto) {
    t = r;
    onmudou();
  }
  const forma = (f: string) => FORMAS.find((x) => x[0] === f)?.[1] ?? f;
  const ativo = $derived(!!t && t.titulo.status !== 'cancelado');
</script>

<Modal bind:aberto={() => id !== null, (v) => { if (!v) id = null; }} titulo={t ? `${t.titulo.codigo} · ${t.titulo.descricao}` : 'Título'} largura="max-w-3xl">
  {#if t}
    <div class="mb-3 flex flex-wrap items-center gap-2 text-[13px]">
      <Badge texto={STATUS[t.titulo.status][0]} tom={STATUS[t.titulo.status][1]} />
      {#if t.vencido}<Badge texto="vencido" tom="amarelo" />{/if}
      <span class="text-texto-2">{t.titulo.pessoa}{t.titulo.referencia ? ` · ${t.titulo.referencia}` : ''}</span>
    </div>
    <div class="grid grid-cols-2 gap-x-6 gap-y-1 text-[13px] sm:grid-cols-4">
      <div><div class="rotulo">Vencimento</div>{dataBr(t.titulo.vencimento)}</div>
      <div><div class="rotulo">Valor</div><span class="num">{moeda(t.titulo.valor)}</span></div>
      <div><div class="rotulo">Retido na nota</div><span class="num">{moeda(t.titulo.retencoes)}</span></div>
      <div><div class="rotulo">Falta</div><b class="num">{moeda(t.saldo)}</b></div>
      <div><div class="rotulo">Categoria</div>{t.titulo.categoria_nome ?? '—'}</div>
      <div><div class="rotulo">Nota fiscal</div>{t.titulo.documento_fiscal ?? '—'}</div>
    </div>
    {#if t.titulo.cancelamento}<p class="mt-2 text-[13px] text-texto-2">Cancelado em {dataBr(t.titulo.cancelamento.em)}: {t.titulo.cancelamento.motivo}</p>{/if}
    <div class="mt-4 rotulo">Baixas</div>
    <table class="tabela">
      <thead><tr><th>Dia</th><th>Conta</th><th>Forma</th><th class="text-right">Abateu</th><th class="text-right">Juros + multa</th><th class="text-right">Desconto</th><th></th></tr></thead>
      <tbody>
        {#each t.baixas as b (b.id)}
          <tr class={b.estornada_em ? 'text-texto-3 line-through' : ''}>
            <td class="text-[12px]">{dataBr(b.data)}</td><td class="text-[12px]">{b.conta_nome}</td><td class="text-[12px]">{forma(b.forma)}</td>
            <td class="num text-right">{moeda(b.valor)}</td><td class="num text-right">{moeda(Number(b.juros) + Number(b.multa))}</td><td class="num text-right">{moeda(b.desconto)}</td>
            <td class="text-right">{#if !b.estornada_em}<button class="btn btn-fantasma btn-sm" onclick={() => (estornar = b.id)}>Estornar</button>{:else}<span class="text-[11px] no-underline">estornada</span>{/if}</td>
          </tr>
        {:else}
          <tr><td colspan="7" class="py-3 text-center text-[13px] text-texto-3">Nenhuma baixa.</td></tr>
        {/each}
      </tbody>
    </table>
  {/if}
  {#snippet rodape()}
    {#if t && ativo}
      <button class="btn btn-fantasma mr-auto" onclick={() => (cancelar = true)}>Cancelar título</button>
      <button class="btn" onclick={() => (editar = true)}>Editar</button>
      {#if Number(t.saldo) > 0}<button class="btn btn-ok" onclick={() => (baixar = true)}>{t.titulo.tipo === 'receber' ? 'Receber' : 'Pagar'}</button>{/if}
    {/if}
    <button class="btn" onclick={() => (id = null)}>Fechar</button>
  {/snippet}
</Modal>

{#if t}
  <BaixaForm bind:aberto={baixar} {t} onfeito={mudou} />
  <TituloForm bind:aberto={editar} tipo={t.titulo.tipo === 'pagar' ? 'pagar' : 'receber'} titulo={t.titulo} onsalvo={() => { carregar(); onmudou(); }} />
  <MotivoForm bind:aberto={cancelar} titulo="Cancelar o título" rotulo="Cancelar o título"
    onconfirmar={async (motivo) => { mudou(await chamar('fin_cancelar', { id: t!.titulo.id, motivo: { motivo, em: null } })); contexto().ok('Título cancelado'); }} />
  <MotivoForm bind:aberto={() => estornar !== null, (v) => { if (!v) estornar = null; }} titulo="Estornar a baixa" rotulo="Estornar"
    onconfirmar={async (motivo) => { mudou(await chamar('fin_estornar', { baixa_id: estornar!, motivo: { motivo, em: null } })); contexto().ok('Baixa estornada'); }} />
{/if}
