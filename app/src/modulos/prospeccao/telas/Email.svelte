<script lang="ts">
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import { CLASSES_RESPOSTA, ESTADOS_ENVIO, SITUACAO_CORREIO, dataHora, entradas, rotulo, tom } from '$lib/formato';
  import type { Classificacao, Envio, RespostaEmail, StatusEmail } from '$lib/tipos';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';

  let s = $state<StatusEmail | null>(null);
  let aba = $state('respostas');
  let respostas = $state<RespostaEmail[] | null>(null);
  let envios = $state<Envio[] | null>(null);
  let lendo = $state(false);
  let aberto = $state<number | null>(null);
  let timer: ReturnType<typeof setInterval> | undefined;

  async function carregar() {
    try {
      s = await chamar('email_status');
      if (aba === 'respostas') respostas = await chamar('email_respostas', {});
      else envios = await chamar('email_envios', { filtro: { estado: aba } });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => {
    timer = setInterval(carregar, 15000);
  });
  onDestroy(() => clearInterval(timer));
  $effect(() => {
    aba;
    carregar();
  });

  async function lerAgora() {
    lendo = true;
    const r = await executar('email_ler_agora', {});
    lendo = false;
    if (r) {
      if (r.formularios) toast.ok(`${r.formularios} contato(s) do formulário do site em Entradas`);
      carregar();
    }
  }
  async function confirmar(r: RespostaEmail, c: Classificacao) {
    if (await executar('email_resposta_confirmar', { id: r.id, classificacao: c }, 'Resposta registrada')) carregar();
  }
  async function cancelar(e: Envio) {
    if (await executar('email_cancelar', { id: e.id }, 'E-mail cancelado')) carregar();
  }
  async function reenviar(e: Envio) {
    if (await executar('email_reenviar', { id: e.id }, 'E-mail de volta à fila')) carregar();
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4 flex flex-wrap items-end justify-between gap-3">
    <div>
      <h1 class="titulo-pagina">E-mail</h1>
      <p class="sub">O Eng envia pelo seu Gmail no ritmo seguro e lê só as respostas aos e-mails que ele mandou.</p>
    </div>
    <div class="flex gap-2">
      <button class="btn" onclick={() => ir('/config?secao=email')}>Configurar</button>
      <!-- [F6-R06] sem o Gmail configurado, a ação principal é a do aviso abaixo ("Configurar o Gmail") -->
      <button class="btn {s?.config.ativo ? 'btn-primario' : ''}" disabled={lendo || !s?.config.ativo} onclick={lerAgora}>{lendo ? 'Lendo…' : 'Ler respostas agora'}</button>
    </div>
  </div>

  {#if !s}
    <Carregando />
  {:else}
    {#if !s.config.ativo}
      <div class="card mb-4"><Vazio titulo="E-mail desligado" texto="Ligue em Configurações → E-mail: endereço do Gmail e uma senha de app (Conta Google → Segurança → Verificação em duas etapas → Senhas de app).">
        {#snippet acao()}<button class="btn btn-primario" onclick={() => ir('/config?secao=email')}>Configurar o Gmail</button>{/snippet}
      </Vazio></div>
    {/if}
    <div class="mb-4 grid grid-cols-2 gap-px overflow-hidden rounded-[4px] border border-borda bg-borda sm:grid-cols-5">
      {#each [
        ['Situação', s.config.ativo ? rotulo(SITUACAO_CORREIO, s.correio.situacao || 'iniciando') : 'Desligado'],
        ['Primeiros contatos hoje', `${s.contagem.primeiros_hoje} / ${s.contagem.limite_hoje}`],
        ['Enviados hoje', String(s.contagem.enviados_hoje)],
        ['Na fila', String(s.contagem.fila)],
        ['Respostas a conferir', String(s.contagem.respostas_pendentes)],
      ] as [r, v] (r)}
        <div class="bg-superficie px-3 py-2"><div class="t-legenda text-texto-3">{r}</div><div class="t-cartao font-semibold">{v}</div></div>
      {/each}
    </div>
    {#if s.correio.ultimo_erro}<div class="mb-4 rounded-[2px] border border-perigo/25 bg-perigo-suave px-3 py-2 t-legenda text-perigo">{s.correio.ultimo_erro}</div>{/if}
    <p class="mb-3 t-legenda text-texto-3">
      Envio em dias úteis das {s.config.hora_inicio}h às {s.config.hora_fim}h, um a cada {Math.round(s.config.intervalo_min_s / 60)} min no mínimo;
      primeiros contatos começam em {s.config.limite_inicial}/dia e sobem {s.config.aumento_semanal} por semana até {s.config.limite_maximo}.
      {#if s.correio.ultima_leitura}Última leitura: {dataHora(s.correio.ultima_leitura)}.{/if}
    </p>

    <div class="mb-3">
      <Abas abas={[
        { id: 'respostas', rotulo: 'Respostas', contagem: s.contagem.respostas_pendentes },
        { id: 'fila', rotulo: 'Na fila', contagem: s.contagem.fila },
        { id: 'enviado', rotulo: 'Enviados' },
        { id: 'erro', rotulo: 'Com erro', contagem: s.contagem.erros },
        { id: 'cancelado', rotulo: 'Cancelados' },
      ]} bind:atual={aba} />
    </div>

    {#if aba === 'respostas'}
      {#if !respostas}<Carregando />
      {:else if !respostas.length}<div class="card"><Vazio titulo="Nenhuma resposta ainda" texto="Quando alguém responder a um e-mail enviado pelo Eng, aparece aqui com a classificação." /></div>
      {:else}
        <div class="card divide-y divide-borda">
          {#each respostas as r (r.id)}
            <div class="px-4 py-3 t-texto">
              <div class="flex flex-wrap items-center gap-2">
                <b>{r.nome_de ?? r.de}</b>
                {#if r.lead_id}<a class="link t-legenda" href="#/leads/{r.lead_id}">{r.lead_nome}</a>{/if}
                <Badge texto={rotulo(CLASSES_RESPOSTA, r.classificacao)} tom={tom(r.classificacao)} />
                {#if r.estado === 'pendente'}<Badge texto="conferir" tom="amarelo" />{/if}
                <span class="t-legenda text-texto-3">{r.classificado_por === 'ia' ? 'pela IA' : r.classificado_por === 'regra' ? 'pelas regras' : 'por você'} · {dataHora(r.recebido_em ?? r.criado_em)}</span>
              </div>
              <div class="t-legenda text-texto-2">{r.assunto}</div>
              <button class="mt-1 block w-full text-left whitespace-pre-line {aberto === r.id ? '' : 'line-clamp-2'}" onclick={() => (aberto = aberto === r.id ? null : r.id)}>{r.texto}</button>
              {#if r.estado === 'pendente'}
                <div class="mt-2 flex flex-wrap gap-1.5">
                  <span class="self-center t-legenda text-texto-3">É isso mesmo?</span>
                  {#each entradas(CLASSES_RESPOSTA) as [k, v] (k)}
                    <button class="btn btn-sm {k === r.classificacao ? 'btn-escolhido' : ''}" onclick={() => confirmar(r, k)}>{v}</button>
                  {/each}
                  {#if r.tarefa_id}<a class="btn btn-sm btn-fantasma" href="#/agenda">Responder (agenda)</a>{/if}
                </div>
              {/if}
            </div>
          {/each}
        </div>
      {/if}
    {:else if !envios}<Carregando />
    {:else if !envios.length}<div class="card"><Vazio titulo="Nada aqui" texto={aba === 'fila' ? 'Envie os aprovados de uma campanha ou a mensagem de uma tarefa.' : ''} /></div>
    {:else}
      <div class="card">
        <table class="tabela">
          <thead><tr><th>Para</th><th>Assunto</th><th>Tipo</th><th>Situação</th><th>Quando</th><th></th></tr></thead>
          <tbody>
            {#each envios as e (e.id)}
              <tr>
                <td><div>{e.nome_para ?? e.para}</div>{#if e.nome_para}<div class="t-legenda text-texto-3">{e.para}</div>{/if}</td>
                <td class="max-w-sm"><div class="truncate">{e.assunto}</div>{#if e.erro}<div class="truncate t-legenda text-perigo" title={e.erro}>{e.erro}</div>{/if}</td>
                <td class="t-legenda">{e.tipo.replace('_', ' ')}</td>
                <td><Badge texto={rotulo(ESTADOS_ENVIO, e.estado)} tom={tom(e.estado)} /></td>
                <td class="t-legenda whitespace-nowrap">{dataHora(e.enviado_em ?? e.agendado_para)}</td>
                <td class="text-right whitespace-nowrap">
                  {#if e.lead_id}<a class="btn btn-fantasma btn-sm" href="#/leads/{e.lead_id}">Lead</a>{/if}
                  {#if e.estado === 'fila'}<button class="btn btn-fantasma btn-sm" onclick={() => cancelar(e)}>Cancelar</button>{/if}
                  {#if e.estado === 'erro'}<button class="btn btn-sm" onclick={() => reenviar(e)}>Tentar de novo</button>{/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  {/if}
</div>
