<script lang="ts">
  // Números por canal (ADR 0036): de onde vêm as vendas — prospecção ativa, quem procura, indicação,
  // licitações e a carteira — com contatos, conversão, ticket, dias até fechar e o custo do inbound.
  import { chamar, tratarErro } from '$lib/api';
  import { inteiro, moedaCurta } from '$lib/formato';
  import type { NumerosCanalVenda } from '$lib/tipos';

  let { iniciais, comMeta = false }: { iniciais: NumerosCanalVenda[]; comMeta?: boolean } = $props();
  let dias = $state(90);
  let canais = $state<NumerosCanalVenda[]>([]);
  $effect(() => {
    canais = iniciais;
  });
  async function trocar(d: number) {
    dias = d;
    try {
      canais = await chamar('vendas_canais', { dias: d });
    } catch (e) {
      tratarErro(e);
    }
  }
  const pctTxt = (v: number | null) => (v == null ? '—' : `${v.toLocaleString('pt-BR', { maximumFractionDigits: 1 })}%`);
  const CONTATOS: Record<string, string> = { ativa: 'leads contatados', inbound: 'contatos que chegaram' };
</script>

<section class="card mt-4">
  <div class="card-titulo">
    <span>Números por canal</span>
    <span class="flex gap-1 font-normal">
      {#each [30, 90, 180, 365] as d (d)}
        <button class="rounded-[2px] border px-2 py-0.5 text-[11px] {dias === d ? 'border-acento bg-acento-suave text-acento' : 'border-borda'}" onclick={() => trocar(d)}>{d} dias</button>
      {/each}
    </span>
  </div>
  <div class="overflow-x-auto">
    <table class="tabela">
      <thead>
        <tr>
          <th>Canal</th><th class="num">Contatos</th><th class="num">Oport.</th><th class="num">Propostas</th><th class="num">Vendas</th>
          <th class="num">Vendido</th><th class="num">Ticket</th><th class="num">Conversão</th><th class="num">Dias p/ fechar</th><th class="num">Custo/venda</th>
          <th class="num">Parte</th>{#if comMeta && dias === 90}<th class="num">Da meta que falta</th>{/if}
        </tr>
      </thead>
      <tbody>
        {#each canais as c (c.canal)}
          <tr>
            <td class="font-medium">{c.rotulo}</td>
            <td class="num" title={CONTATOS[c.canal] ?? 'oportunidades criadas'}>{inteiro(c.contatos)}</td>
            <td class="num">{inteiro(c.oportunidades)}</td>
            <td class="num">{inteiro(c.propostas)}</td>
            <td class="num">{c.ganhas}{#if c.perdidas}<span class="text-texto-3"> / {c.perdidas} perd.</span>{/if}</td>
            <td class="num font-semibold">{moedaCurta(c.valor)}</td>
            <td class="num">{c.ticket_medio ? moedaCurta(c.ticket_medio) : '—'}</td>
            <td class="num">{pctTxt(c.conversao_pct)}</td>
            <td class="num">{c.dias_para_fechar ?? '—'}</td>
            <td class="num">{c.custo ? (c.custo_por_venda ? moedaCurta(c.custo_por_venda) : `${moedaCurta(c.custo)} sem venda`) : '—'}</td>
            <td class="num">{pctTxt(c.participacao_pct)}</td>
            {#if comMeta && dias === 90}<td class="num">{c.meta_mes ? moedaCurta(c.meta_mes) : '—'}</td>{/if}
          </tr>
        {/each}
      </tbody>
    </table>
  </div>
  <p class="px-4 py-2 text-[11px] text-texto-3">
    Pelo campo "de onde veio" da oportunidade. Contatos: leads contatados na prospecção ativa, contatos registrados em Entradas no inbound, oportunidades nos outros. Custo: o que você lançou em Entradas → Custos.
    {#if comMeta}A meta que falta é repartida pela parte de cada canal no vendido dos últimos 90 dias.{/if}
  </p>
</section>
