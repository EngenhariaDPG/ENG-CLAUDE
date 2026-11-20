<script lang="ts">
  // O Resumo do projeto, só de leitura (F3-R06, docs/acabamento/fase-3.md): o andamento e o prazo, as
  // três próximas etapas do cronograma, o que falta (os documentos que os serviços pedem e as parcelas
  // vencidas) e o resultado (receita, despesa e margem). Editar a ficha fica na aba Dados; cada bloco
  // leva à aba onde a coisa se resolve (`onaba`).
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { DocumentoPedido, ProjetoCompleto, ResultadoProjeto } from '../../gerado/api';
  import { data as dataBr, moeda } from '$lib/formato';
  import Historico from '../../ui/Historico.svelte';

  let { projeto, onaba, versao = 0 }: { projeto: ProjetoCompleto; onaba: (aba: string) => void; versao?: number } = $props();
  let resultado = $state<ResultadoProjeto | null>(null);
  let pedidos = $state<DocumentoPedido[]>([]);

  onMount(async () => {
    try {
      const id = projeto.resumo.id;
      [resultado, pedidos] = await Promise.all([
        chamar('resultado_projeto', { id }),
        chamar('documento_pendentes', { alvo: 'projeto', id }),
      ]);
    } catch (e) {
      tratarErro(e);
    }
  });

  const r = $derived(projeto.resumo);
  /** As três próximas etapas que não terminaram, a que vence primeiro no alto (atrasadas incluídas). */
  const proximas = $derived(
    projeto.cronograma
      .map((e, i) => ({ e, c: projeto.calculo.etapas[i] }))
      .filter(({ e, c }) => c && !c.grupo && !e.concluida_em)
      .sort((a, b) => a.c.fim.localeCompare(b.c.fim))
      .slice(0, 3),
  );
  const faltam = $derived(pedidos.filter((d) => !d.documento_id));
  const hoje = new Date().toISOString().slice(0, 10);
  const vencidas = $derived(
    (resultado?.financeiro?.titulos ?? []).filter((t) => t.tipo === 'receber' && !['quitado', 'cancelado', 'pago'].includes(t.status) && t.vencimento < hoje),
  );
</script>

<div class="grid gap-3 sm:grid-cols-2 lg:grid-cols-4">
  <button class="card px-4 py-3 text-left" onclick={() => onaba('cronograma')}>
    <div class="text-[11px] text-texto-3 uppercase">Feito</div>
    <div class="num text-[22px] font-semibold">{r.percentual}%</div>
    <div class="mt-1 h-1.5 rounded-full bg-superficie-2"><div class="h-1.5 rounded-full bg-acento" style="width: {r.percentual}%"></div></div>
  </button>
  <button class="card px-4 py-3 text-left" onclick={() => onaba('cronograma')}>
    <div class="text-[11px] text-texto-3 uppercase">Fim pelo cronograma</div>
    <div class="num text-[22px] font-semibold {r.atrasado ? 'text-perigo' : ''}">{r.fim ? dataBr(r.fim) : '—'}</div>
    <div class="text-[11px] text-texto-3">{r.entregue_em ? `entregue em ${dataBr(r.entregue_em)}` : r.dados.entrega_prevista ? `entrega combinada ${dataBr(r.dados.entrega_prevista)}` : 'sem entrega combinada'}</div>
  </button>
  <button class="card px-4 py-3 text-left" onclick={() => onaba('cronograma')}>
    <div class="text-[11px] text-texto-3 uppercase">Etapas atrasadas</div>
    <div class="num text-[22px] font-semibold {r.etapas_atrasadas ? 'text-perigo' : ''}">{r.etapas_atrasadas}</div>
    <div class="text-[11px] text-texto-3">de {r.etapas} no cronograma</div>
  </button>
  <button class="card px-4 py-3 text-left" onclick={() => onaba('financeiro')}>
    <div class="text-[11px] text-texto-3 uppercase">Resultado</div>
    <div class="num text-[22px] font-semibold">{resultado ? moeda(resultado.resultado) : '—'}</div>
    <div class="text-[11px] text-texto-3">{resultado?.margem != null ? `margem ${resultado.margem}%` : 'sem receita ainda'}</div>
  </button>
</div>

<div class="mt-4 grid gap-4 lg:grid-cols-[1fr_320px]">
  <div class="space-y-4">
    <section class="card" data-proximas>
      <div class="card-titulo">Próximas etapas <button class="btn btn-sm ml-auto font-normal" onclick={() => onaba('cronograma')}>Abrir o cronograma</button></div>
      <div class="divide-y divide-borda text-[13px]">
        {#each proximas as { e, c } (e.id)}
          <div class="flex items-center gap-2 px-4 py-2">
            <span class="font-medium">{e.nome}</span>
            {#if e.responsavel}<span class="text-[12px] text-texto-3">{e.responsavel}</span>{/if}
            <span class="ml-auto text-[12px] {c.atrasada ? 'text-perigo' : 'text-texto-2'}">{c.atrasada ? 'atrasada desde' : 'até'} {dataBr(c.fim)}</span>
          </div>
        {:else}
          <p class="px-4 py-4 text-[13px] text-texto-3">{projeto.cronograma.length ? 'Todas as etapas terminaram.' : 'Monte o cronograma na aba Cronograma.'}</p>
        {/each}
      </div>
    </section>
    <section class="card" data-resultado>
      <div class="card-titulo">Resultado <button class="btn btn-sm ml-auto font-normal" onclick={() => onaba('financeiro')}>Abrir o financeiro</button></div>
      {#if resultado}
        <div class="grid grid-cols-3 gap-3 px-4 py-3 text-[13px]">
          <div><div class="text-[11px] text-texto-3">Receita (contratado)</div><div class="num font-medium">{moeda(resultado.contratado)}</div></div>
          <div><div class="text-[11px] text-texto-3">Despesa (OS e lançamentos)</div><div class="num font-medium">{moeda(Number(resultado.custo_os) + Number(resultado.despesas ?? 0))}</div></div>
          <div><div class="text-[11px] text-texto-3">Margem</div><div class="num font-medium">{resultado.margem != null ? `${resultado.margem}%` : '—'}</div></div>
        </div>
      {/if}
    </section>
  </div>
  <div class="space-y-4">
    <section class="card" data-falta>
      <div class="card-titulo">O que falta <span class="font-normal text-texto-3">{faltam.length + vencidas.length}</span></div>
      {#each faltam as d (d.nome + d.servico)}
        <button class="flex w-full items-center gap-2 px-4 py-2 text-left text-[13px] hover:bg-superficie-2" onclick={() => onaba('documentos')}>
          <span class="min-w-0 flex-1 truncate">Documento: {d.nome}</span><span class="text-[11px] text-texto-3">{d.servico}</span>
        </button>
      {/each}
      {#each vencidas as t (t.id)}
        <button class="flex w-full items-center gap-2 px-4 py-2 text-left text-[13px] hover:bg-superficie-2" onclick={() => onaba('financeiro')}>
          <span class="min-w-0 flex-1 truncate text-perigo">Parcela vencida: {moeda(t.valor)}</span><span class="text-[11px] text-texto-3">{dataBr(t.vencimento)}</span>
        </button>
      {/each}
      {#if !faltam.length && !vencidas.length}<p class="px-4 py-3 text-[12px] text-texto-3">Nada faltando.</p>{/if}
    </section>
    <Historico entidade="projeto" id={r.id} {versao} />
  </div>
</div>
