<script lang="ts">
  // Qualificação da oportunidade (ADR 0032): por que compra agora, até quando, quem decide, verba;
  // o roteiro da visita técnica (o checklist do serviço) e as objeções com a resposta sugerida.
  // Desde a 2.43 (F4-R04) mora na aba "Qualificação e visita" da oportunidade; com a oportunidade
  // ganha ou perdida (`fechada`), o "Falta saber" e as objeções saem: não há mais o que perguntar.
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { data, dataHora } from '$lib/formato';
  import type { FichaQualificacao, MotivoCompra, PassoRoteiro, TipoObjecao, Verba } from '$lib/tipos';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';

  let { oportunidadeId, onmudou, fechada = false }: { oportunidadeId: number; onmudou?: () => void; fechada?: boolean } = $props();

  const MOTIVOS: Record<MotivoCompra, string> = {
    obrigacao_legal: 'Obrigação legal (NR, lei)', fiscalizacao: 'Fiscalização ou notificação', acidente: 'Acidente ou quase acidente',
    cliente_exige: 'Cliente ou contratante exige', seguro: 'Seguradora exige', licitacao: 'Licitação ou habilitação', melhoria: 'Melhoria (sem obrigação)', outro: 'Outro',
  };
  const VERBAS: Record<Verba, string> = { tem: 'Tem verba aprovada', precisa_aprovar: 'Precisa aprovar', nao_tem: 'Não tem verba', nao_sabe: 'Não sei' };

  let f = $state<FichaQualificacao | null>(null);
  let aberto = $state(false);
  let d = $state({
    motivo_compra: '' as MotivoCompra | '', motivo_detalhe: '', prazo: '', decisor: '', falou_com_decisor: false, verba: '' as Verba | '',
    concorrentes: '', tamanho: '', visita_em: '', visita_obs: '', roteiro: [] as PassoRoteiro[],
  });
  let novoPasso = $state('');
  let objTipo = $state<TipoObjecao>('preco');
  let objTexto = $state('');

  function preencher(x: FichaQualificacao) {
    f = x;
    const q = x.ficha;
    d = {
      motivo_compra: (q.motivo_compra ?? '') as MotivoCompra | '', motivo_detalhe: q.motivo_detalhe ?? '', prazo: q.prazo ?? '', decisor: q.decisor ?? '',
      falou_com_decisor: q.falou_com_decisor, verba: (q.verba ?? '') as Verba | '', concorrentes: q.concorrentes ?? '', tamanho: q.tamanho ?? '',
      visita_em: q.visita_em ?? '', visita_obs: q.visita_obs ?? '', roteiro: q.roteiro.map((p) => ({ ...p })),
    };
  }
  onMount(async () => {
    try {
      preencher(await chamar('qualificacao_ver', { oportunidade_id: oportunidadeId }));
      // 2.42 (ADR 0049): abre fechada, mostrando o resumo e o que falta saber; antes abria o formulário
      // inteiro quando a ficha nunca tinha sido preenchida, e a oportunidade virava um questionário
      aberto = false;
    } catch (e) {
      tratarErro(e);
    }
  });
  async function salvar() {
    const r = await executar('qualificacao_salvar', {
      oportunidade_id: oportunidadeId,
      dados: {
        motivo_compra: d.motivo_compra || null, motivo_detalhe: d.motivo_detalhe || null, prazo: d.prazo || null, decisor: d.decisor || null,
        falou_com_decisor: d.falou_com_decisor, verba: d.verba || null, concorrentes: d.concorrentes || null, tamanho: d.tamanho || null,
        visita_em: d.visita_em || null, visita_obs: d.visita_obs || null, roteiro: d.roteiro,
      },
    }, 'Qualificação salva');
    if (r) preencher(r);
  }
  async function registrarObjecao() {
    const r = await executar('qualificacao_objecao', { oportunidade_id: oportunidadeId, tipo: objTipo, texto: objTexto || null }, 'Objeção registrada');
    if (r) {
      objTexto = '';
      f = r;
      onmudou?.();
    }
  }
  const resposta = $derived(f?.respostas.find((r) => r.tipo === objTipo));
  const rotuloObj = (t: string) => f?.respostas.find((r) => r.tipo === t)?.rotulo ?? t;
</script>

{#if f}
  <section class="card">
    <div class="card-titulo">
      <span>Qualificação <Badge texto={`${f.nota}/100`} tom={f.nota >= 75 ? 'verde' : f.nota >= 50 ? 'amarelo' : 'vermelho'} /></span>
      <button class="btn btn-sm" onclick={() => (aberto = !aberto)}>{aberto ? 'Fechar' : f.ficha.atualizado_em ? 'Editar' : 'Preencher'}</button>
    </div>
    {#if f.falta.length && !fechada}
      <p class="px-4 pt-2 text-[12px] text-texto-2">Falta saber: {f.falta.join('; ')}.</p>
    {/if}
    {#if !aberto}
      <dl class="grid grid-cols-2 gap-x-4 gap-y-1 px-4 py-3 text-[12px]">
        <dt class="text-texto-3">Por que agora</dt><dd>{d.motivo_compra ? MOTIVOS[d.motivo_compra] : '—'}{d.motivo_detalhe ? ` · ${d.motivo_detalhe}` : ''}</dd>
        <dt class="text-texto-3">Até quando</dt><dd>{d.prazo ? data(d.prazo) : '—'}</dd>
        <dt class="text-texto-3">Quem decide</dt><dd>{d.decisor || '—'}{d.falou_com_decisor ? ' (já falou)' : ''}</dd>
        <dt class="text-texto-3">Verba</dt><dd>{d.verba ? VERBAS[d.verba] : '—'}</dd>
        {#if d.visita_em}<dt class="text-texto-3">Visita técnica</dt><dd>{data(d.visita_em)} · {d.roteiro.filter((p) => p.feito).length}/{d.roteiro.length} do roteiro</dd>{/if}
      </dl>
    {:else}
      <div class="grade-form px-4 py-3">
        <Campo rotulo="Por que precisa agora">
          <select class="input" bind:value={d.motivo_compra}><option value="">—</option>{#each Object.entries(MOTIVOS) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
        </Campo>
        <Campo rotulo="Detalhe" dica="qual NR, qual fiscalização, qual cliente"><input class="input" bind:value={d.motivo_detalhe} /></Campo>
        <Campo rotulo="Até quando precisa"><input class="input" type="date" bind:value={d.prazo} /></Campo>
        <Campo rotulo="Verba">
          <select class="input" bind:value={d.verba}><option value="">—</option>{#each Object.entries(VERBAS) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
        </Campo>
        <Campo rotulo="Quem decide (nome e cargo)"><input class="input" bind:value={d.decisor} /></Campo>
        <label class="flex items-center gap-2 self-end pb-2 text-[13px]"><input type="checkbox" bind:checked={d.falou_com_decisor} /> Já falei com quem decide</label>
        <Campo rotulo="Concorrentes"><input class="input" bind:value={d.concorrentes} /></Campo>
        <Campo rotulo="Tamanho" dica="quantos equipamentos, área, pontos"><input class="input" bind:value={d.tamanho} /></Campo>
        <Campo rotulo="Visita técnica em"><input class="input" type="date" bind:value={d.visita_em} /></Campo>
        <Campo rotulo="O que ficou da visita"><input class="input" bind:value={d.visita_obs} /></Campo>
        <div class="inteiro">
          <div class="rotulo">Roteiro da visita <span class="font-normal text-texto-3">(do checklist do serviço no catálogo)</span></div>
          {#each d.roteiro as p, i (i)}
            <div class="mb-1 flex items-center gap-2 text-[13px]">
              <input type="checkbox" bind:checked={p.feito} />
              <span class="w-64 shrink-0 {p.feito ? 'text-texto-3 line-through' : ''}">{p.item}</span>
              <input class="input" bind:value={p.obs} placeholder="medidas, quantidades, observação" />
            </div>
          {/each}
          <div class="flex gap-2"><input class="input" bind:value={novoPasso} placeholder="Acrescentar item ao roteiro" />
            <button class="btn btn-sm" type="button" onclick={() => { if (novoPasso.trim()) { d.roteiro = [...d.roteiro, { item: novoPasso.trim(), feito: false, obs: null }]; novoPasso = ''; } }}>Acrescentar</button></div>
        </div>
        <div class="inteiro flex justify-end"><button class="btn btn-primario" onclick={salvar}>Salvar qualificação</button></div>
      </div>
    {/if}

    {#if !fechada}
    <div class="border-t border-borda px-4 py-3" data-objecoes>
      <div class="rotulo">Objeções</div>
      {#each f.ficha.objecoes as o, i (i)}
        <div class="text-[12px]"><b>{rotuloObj(o.tipo)}</b>{o.texto ? ` — ${o.texto}` : ''} <span class="text-texto-3">{dataHora(o.em)}</span></div>
      {/each}
      <div class="mt-2 flex flex-wrap gap-2">
        <select class="input w-56" bind:value={objTipo}>{#each f.respostas as r (r.tipo)}<option value={r.tipo}>{r.rotulo}</option>{/each}</select>
        <input class="input flex-1" bind:value={objTexto} placeholder="O que o cliente disse" />
        <button class="btn btn-sm" onclick={registrarObjecao}>Registrar</button>
      </div>
      {#if resposta}<p class="mt-2 rounded-[2px] bg-superficie-2 px-3 py-2 text-[12px] text-texto-2"><b>Como responder:</b> {resposta.resposta}</p>{/if}
    </div>
    {/if}
  </section>
{/if}
