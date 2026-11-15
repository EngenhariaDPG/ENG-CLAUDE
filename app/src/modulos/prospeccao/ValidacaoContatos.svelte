<script lang="ts">
  import { abrirLink, chamar, executar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { ContatoLead, Validacao } from '$lib/tipos';
  import { dataHora, FONTES_CONTATO, rotulo, SITUACAO_VALIDACAO, STATUS_CONTATO, telefone, TOM_CONTATO, TOM_VALIDACAO } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let {
    leadId,
    validacao,
    site = null,
    redes = [],
    socio = null,
    aoMudar,
  }: {
    leadId: number;
    validacao: Validacao;
    site?: string | null;
    redes?: string[];
    socio?: { nome: string; qualificacao: string } | null;
    aoMudar: () => void;
  } = $props();

  let validando = $state(false);
  let mapsOk = $state(false);
  let usoMaps = $state('');
  let novo = $state<{ tipo: string; valor: string } | null>(null);

  $effect(() => {
    chamar('validacao_status')
      .then((s) => {
        mapsOk = s.maps_configurado;
        usoMaps = `${s.maps_uso_mes}/${s.maps_limite_mes} consultas ao Maps neste mês`;
      })
      .catch(() => {});
  });

  const val = (c: ContatoLead) => (c.tipo === 'email' ? c.valor : telefone(c.valor));
  const manual = (c: ContatoLead) => c.status.endsWith('_engenheiro');
  const escolhido = (c: ContatoLead) => {
    const e = validacao.escolhidos;
    return c.valor === e.telefone || c.valor === e.whatsapp || c.valor === e.email;
  };

  async function validar(deNovo = false) {
    validando = true;
    try {
      const r = await chamar('lead_validar', { id: leadId, maps: true, de_novo: deNovo });
      toast.ok(SITUACAO_VALIDACAO[r.situacao] ?? 'Contatos validados');
      for (const a of r.avisos) toast.info(a);
      aoMudar();
    } catch (e) {
      tratarErro(e);
    } finally {
      validando = false;
    }
  }
  async function marcar(c: ContatoLead, certo: boolean | null) {
    const ok = certo === null ? 'Devolvido para a validação automática' : certo ? 'Contato confirmado' : 'Contato marcado como errado';
    if (await executar('lead_contato_marcar', { id: c.id, certo }, ok)) aoMudar();
  }
  async function adicionar() {
    if (!novo) return;
    if (await executar('lead_contato_adicionar', { id: leadId, tipo: novo.tipo, valor: novo.valor }, 'Contato acrescentado')) {
      novo = null;
      aoMudar();
    }
  }
</script>

<section class="card">
  <div class="card-titulo flex items-center gap-2">
    Contatos
    <span class="ml-auto"><Badge texto={rotulo(SITUACAO_VALIDACAO, validacao.situacao)} tom={TOM_VALIDACAO[validacao.situacao] ?? 'cinza'} /></span>
  </div>
  <div class="space-y-3 p-4 text-[13px]">
    {#if validacao.situacao === 'fechada'}
      <p class="rounded-[2px] border border-perigo/40 bg-perigo/10 px-3 py-2 text-perigo">O Google Maps diz que esta empresa fechou definitivamente. Confira antes de abordar.</p>
    {/if}
    {#if validacao.validado_em}
      <p class="text-[12px] text-texto-2">{validacao.resumo}</p>
    {:else}
      <p class="text-[12px] text-texto-3">Os contatos da Receita ainda não foram conferidos com o site, a busca e o Google Maps.</p>
    {/if}

    {#if validacao.contatos.length}
      <ul class="divide-y divide-borda rounded-[2px] border border-borda">
        {#each validacao.contatos as c (c.id)}
          <li class="px-3 py-2 {['suspeito_contador', 'invalido', 'errado_engenheiro'].includes(c.status) ? 'opacity-70' : ''}">
            <div class="flex flex-wrap items-center gap-1.5">
              <Icone nome={c.tipo === 'email' ? 'email' : c.tipo === 'whatsapp' ? 'whatsapp' : 'telefone'} tamanho={13} />
              <span class="font-medium {['suspeito_contador', 'invalido', 'errado_engenheiro'].includes(c.status) ? 'line-through' : ''}">{val(c)}</span>
              {#if escolhido(c)}<span class="text-[11px] text-ok" title="O Eng usa este para abordar">★ usar</span>{/if}
              <span class="ml-auto"><Badge texto={rotulo(STATUS_CONTATO, c.status)} tom={TOM_CONTATO[c.status] ?? 'cinza'} /></span>
            </div>
            <div class="mt-0.5 text-[11px] text-texto-3">
              {#each c.fontes ?? [] as f, i (i)}
                {#if i > 0} · {/if}
                {#if f.url && f.tipo !== 'receita'}
                  <button class="link" title={f.titulo || f.url} onclick={() => f.url && abrirLink(f.url)}>{FONTES_CONTATO[f.tipo] ?? f.tipo}</button>
                {:else}{FONTES_CONTATO[f.tipo] ?? f.tipo}{/if}
              {/each}
              {#if c.observacao}<div class="text-texto-2">{c.observacao}</div>{/if}
            </div>
            <div class="mt-1 flex gap-1">
              {#if c.status !== 'confirmado_engenheiro'}<button class="btn btn-sm btn-fantasma" onclick={() => marcar(c, true)}>Está certo</button>{/if}
              {#if c.status !== 'errado_engenheiro'}<button class="btn btn-sm btn-fantasma" onclick={() => marcar(c, false)}>Está errado</button>{/if}
              {#if manual(c) && c.da_receita}<button class="btn btn-sm btn-fantasma" onclick={() => marcar(c, null)} title="Deixa a validação automática decidir">Automático</button>{/if}
            </div>
          </li>
        {/each}
      </ul>
    {:else if validacao.validado_em}
      <p class="text-texto-3">Nenhum telefone ou e-mail encontrado.</p>
    {/if}

    {#if validacao.maps}
      <div class="rounded-[2px] bg-superficie-2 px-3 py-2 text-[12px]">
        {#if validacao.maps.nao_achou}
          <span class="text-texto-2">Google Maps:</span> nada parecido com esta empresa na cidade.
        {:else}
          <span class="text-texto-2">Google Maps:</span>
          <button class="link" onclick={() => validacao.maps && abrirLink(validacao.maps.place_id.startsWith('https://') ? validacao.maps.place_id : `https://www.google.com/maps/place/?q=place_id:${validacao.maps.place_id}`)}>{validacao.maps.nome}</button>
          {#if validacao.maps.endereco}<div class="text-texto-3">{validacao.maps.endereco}</div>{/if}
          {#if validacao.maps.telefone}<div>{telefone(validacao.maps.telefone)}</div>{/if}
        {/if}
        <div class="text-[11px] text-texto-3">consultado em {dataHora(validacao.maps.consultado_em)}</div>
      </div>
    {/if}

    {#if site}<div><span class="text-texto-2">Site:</span> <button class="link" onclick={() => site && abrirLink(site)}>{site.replace(/^https?:\/\//, '').replace(/\/$/, '')}</button></div>{/if}
    {#each redes as r (r)}<div><button class="link" onclick={() => abrirLink(r)}>{r.replace(/^https?:\/\/(www\.)?/, '')}</button></div>{/each}
    {#if socio}<div><span class="text-texto-2">Sócio:</span> {socio.nome} ({socio.qualificacao})</div>{/if}

    {#if novo}
      <form class="flex flex-wrap gap-1" onsubmit={(e) => { e.preventDefault(); adicionar(); }}>
        <select class="input w-28" bind:value={novo.tipo}><option value="telefone">Telefone</option><option value="whatsapp">WhatsApp</option><option value="email">E-mail</option></select>
        <input class="input min-w-0 flex-1" bind:value={novo.valor} placeholder={novo.tipo === 'email' ? 'nome@empresa.com.br' : '(31) 99999-0000'} />
        <button class="btn btn-sm btn-primario">Salvar</button>
        <button type="button" class="btn btn-sm" onclick={() => (novo = null)}>Cancelar</button>
      </form>
    {/if}

    <div class="flex flex-wrap items-center gap-2">
      <button class="btn btn-sm" disabled={validando} onclick={() => validar(false)}>
        {validando ? 'Validando…' : validacao.validado_em ? 'Validar de novo' : 'Validar contatos'}
      </button>
      {#if mapsOk && validacao.maps && !validando}
        <button class="btn btn-sm btn-fantasma" onclick={() => validar(true)} title="Gasta uma consulta do mês">Consultar o Maps de novo</button>
      {/if}
      {#if !novo}<button class="btn btn-sm btn-fantasma" onclick={() => (novo = { tipo: 'telefone', valor: '' })}>+ Contato que você achou</button>{/if}
    </div>
    <p class="text-[11px] text-texto-3">
      {#if mapsOk}{usoMaps}.{:else}Sem chave do Google Maps: valida com o site, a busca e a base da Receita. <a class="link" href="#/config?secao=validacao">Configurar</a>{/if}
    </p>
  </div>
</section>
