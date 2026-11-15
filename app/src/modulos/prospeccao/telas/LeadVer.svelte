<script lang="ts">
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import type { Comandos } from '$lib/gerado/api';
  import { onDestroy, onMount } from 'svelte';
  import { abrirLink, chamar, copiar, executar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import type { Canal, Estagio, LeadVer, Mensagem } from '$lib/tipos';
  import { CANAIS, ESTAGIOS, ETAPAS_LEAD, SITUACAO_VALIDACAO, TOM_VALIDACAO, cep, cnae, cnpj, data, dataHora, entradas, hojeISO, moeda, paraDecimal, rotulo, somarDias, telefone, tom, tomNota } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Icone from '$lib/ui/Icone.svelte';
  import ValidacaoContatos from '../ValidacaoContatos.svelte';
  import RaioX from '../RaioX.svelte';
  import RoteiroLigacao from '../RoteiroLigacao.svelte';
  import { rota } from '$lib/rota.svelte';
  import type { RaioXGravado } from '$lib/tipos';

  let { id }: { id: number } = $props();

  let v = $state<LeadVer | null>(null);
  let canal = $state<Canal | ''>('');
  let texto = $state('');
  let assunto = $state('');
  let editado = $state(false);
  let timer: ReturnType<typeof setTimeout> | undefined;
  let fonteAberta = $state<number | null>(null);

  let raio = $state<RaioXGravado | null>(null);
  let gerandoRaio = $state(false);
  async function gerarRaio(ia: boolean) {
    gerandoRaio = true;
    try {
      raio = await chamar('raio_x_lead_gerar', { id, ia });
    } catch (e) {
      tratarErro(e);
    } finally {
      gerandoRaio = false;
    }
  }

  async function carregar(manterEdicao = false) {
    clearTimeout(timer);
    try {
      chamar('raio_x_lead', { id }).then((r) => (raio = r)).catch(() => {});
      v = await chamar('lead_ver', { id });
      const canais = [...new Set([...v.mensagens.map((m) => m.canal), ...v.campanha.canais])];
      if (!canal || !canais.includes(canal)) canal = v.mensagens[0]?.canal ?? v.campanha.canais[0] ?? 'whatsapp';
      if (!manterEdicao || !editado) carregarMensagem();
      const l = v.lead;
      if (l.etapa === 'novo' || l.etapa === 'pesquisando' || l.forcar_mensagens) timer = setTimeout(() => carregar(true), 3000);
    } catch (e) {
      tratarErro(e);
    }
  }
  let gmailAtivo = $state(false);
  // roteiro de ligação (ADR 0035): abre sozinho quando vem da agenda (?ligar=1&tarefa=N)
  let roteiro = $state(false);
  let tarefaLigacao = $state<number | null>(null);
  onMount(() => {
    carregar();
    if (rota.consulta.get('ligar')) {
      tarefaLigacao = Number(rota.consulta.get('tarefa')) || null;
      roteiro = true;
    }
    chamar('email_status').then((x) => (gmailAtivo = x.config.ativo)).catch(() => {});
  });
  async function enviarGmail() {
    if (await executar('email_enfileirar_lead', { id }, 'E-mail na fila do Gmail; o contato é registrado quando sair')) carregar();
  }
  onDestroy(() => clearTimeout(timer));

  function msg(c: string): Mensagem | undefined {
    return v?.mensagens.find((m) => m.canal === c);
  }
  function carregarMensagem() {
    const m = msg(canal);
    texto = m?.conteudo ?? '';
    assunto = m?.assunto ?? '';
    editado = false;
  }
  function trocarCanal(c: Canal) {
    if (editado && !confirm('Descartar as alterações desta mensagem?')) return;
    canal = c;
    carregarMensagem();
  }

  async function salvarMensagem() {
    if (!canal) return;
    const r = await executar('lead_mensagem_salvar', { id, dados: { canal, assunto: assunto || null, conteudo: texto } }, 'Mensagem salva');
    if (r && v) {
      v.mensagens = r;
      editado = false;
    }
  }

  const numeroWa = $derived(v?.links.whatsapp?.match(/wa\.me\/(\d+)/)?.[1] ?? null);
  const emailDestino = $derived(v?.links.email?.match(/^mailto:([^?]+)/)?.[1] ?? null);
  let perguntarEnvio = $state<Canal | null>(null);

  async function abrirWhatsapp() {
    if (!numeroWa) return;
    if (editado) await salvarMensagem();
    abrirLink(`https://wa.me/${numeroWa}?text=${encodeURIComponent(texto)}`);
    perguntarEnvio = 'whatsapp';
  }
  async function abrirEmail() {
    if (!emailDestino) return;
    if (editado) await salvarMensagem();
    abrirLink(`mailto:${emailDestino}?subject=${encodeURIComponent(assunto)}&body=${encodeURIComponent(texto)}`);
    perguntarEnvio = 'email';
  }

  type AcaoLead = 'lead_reprocessar' | 'lead_gerar_mensagens' | 'lead_registrar_contato' | 'lead_descartar' | 'lead_aprovar' | 'lead_editar_pesquisa';
  /** Ação sobre este lead: executa, religa a fila quando precisa e recarrega. */
  async function acao<K extends AcaoLead>(cmd: K, args: Omit<Comandos[K]['entrada'], 'id'>, ok?: string) {
    const r = await executar(cmd, { id, ...args } as Comandos[K]['entrada'], ok);
    if (r) {
      if (cmd === 'lead_reprocessar' || cmd === 'lead_gerar_mensagens') chamar('fila_ligar').catch(() => {});
      carregar();
    }
    return r;
  }

  // ---- registrar contato
  let contato = $state(false);
  let ct = $state({ canal: 'whatsapp' as Canal, resultado: 'enviado', descricao: '', retornar_em: '' });
  function abrirContato(c?: Canal) {
    ct = { canal: c ?? (canal || 'whatsapp'), resultado: 'enviado', descricao: '', retornar_em: somarDias(hojeISO(), 7) };
    contato = true;
    perguntarEnvio = null;
  }
  async function registrarContato() {
    const dados = { ...ct, retornar_em: ct.resultado === 'retornar' ? ct.retornar_em || null : null };
    const ok = ct.resultado === 'retornar' ? 'Contato registrado; o retorno está na agenda'
      : ct.resultado === 'interessado' ? 'Contato registrado; tarefa para converter criada na agenda' : 'Contato registrado';
    if (await acao('lead_registrar_contato', { dados }, ok)) contato = false;
  }
  const formRegistrarContato = new Formulario(registrarContato);
  async function marcarEnviado(c: Canal) {
    perguntarEnvio = null;
    await acao('lead_registrar_contato', { dados: { canal: c, resultado: 'enviado' } }, 'Envio registrado');
  }

  // ---- descartar
  let descartar = $state(false);
  let ds = $state({ motivo: '', nao_contatar: false });
  async function confirmarDescarte() {
    if (await acao('lead_descartar', { motivo: ds.motivo || null, nao_contatar: ds.nao_contatar }, 'Lead descartado')) descartar = false;
  }
  const formConfirmarDescarte = new Formulario(confirmarDescarte);

  // ---- converter
  let converter = $state(false);
  let cv = $state({ valor: '', titulo: '', estagio: 'qualificacao' as Estagio });
  async function confirmarConversao() {
    const r = await executar('lead_converter', {
      id,
      dados: { valor_estimado: paraDecimal(cv.valor), titulo: cv.titulo || null, estagio: cv.estagio },
    });
    if (r) {
      converter = false;
      toast.ok(r.empresa_existente ? 'Oportunidade criada na empresa já cadastrada' : 'Empresa cadastrada e oportunidade criada');
      ir(`/oportunidades/${r.oportunidade_id}`);
    }
  }
  const formConfirmarConversao = new Formulario(confirmarConversao);

  function tecla(e: KeyboardEvent) {
    const t = e.target as HTMLElement;
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA' || t.tagName === 'SELECT') || document.querySelector('[role=dialog]')) return;
    if (e.key === 'ArrowRight' && v?.proximo) ir(`/leads/${v.proximo}`);
    if (e.key === 'ArrowLeft' && v?.anterior) ir(`/leads/${v.anterior}`);
  }

  const l = $derived(v?.lead);
  const processando = $derived(!!l && (l.etapa === 'novo' || l.etapa === 'pesquisando'));
  const escrevendo = $derived(!!l && l.forcar_mensagens && l.etapa === 'pesquisado');
  const podeConverter = $derived(!!l && ['novo', 'pesquisado', 'mensagens', 'aprovado', 'contatado'].includes(l.etapa));

  // ---- pesquisa feita à mão
  let pesquisa = $state(false);
  let pq = $state({ site: '', resumo: '', notas: '', nota: '' as string | number, decisor: '', telefones: '', emails: '', whatsapp: '' });
  function abrirPesquisa() {
    if (!l) return;
    pq = {
      site: l.site ?? '', resumo: l.resumo ?? '', notas: l.notas ?? '', nota: l.nota ?? '', decisor: l.decisor ?? '',
      telefones: (l.contatos?.telefones ?? []).join('\n'), emails: (l.contatos?.emails ?? []).join('\n'), whatsapp: (l.contatos?.whatsapp ?? []).join('\n'),
    };
    pesquisa = true;
  }
  const linhas = (t: string) => t.split(/[\n,;]+/).map((x) => x.trim()).filter(Boolean);
  async function salvarPesquisa() {
    const dados = {
      site: pq.site, resumo: pq.resumo, notas: pq.notas, decisor: pq.decisor,
      nota: pq.nota === '' ? null : Number(pq.nota),
      telefones: linhas(pq.telefones), emails: linhas(pq.emails), whatsapp: linhas(pq.whatsapp),
    };
    if (await acao('lead_editar_pesquisa', { dados }, 'Pesquisa salva')) pesquisa = false;
  }
  const formSalvarPesquisa = new Formulario(salvarPesquisa);
  const rotuloResultado: Record<string, string> = {
    enviado: 'Mensagem enviada / contato feito',
    sem_resposta: 'Sem resposta',
    interessado: 'Demonstrou interesse',
    retornar: 'Pediu retorno depois',
    sem_interesse: 'Sem interesse (descarta)',
    nao_contatar: 'Pediu para não ser contatado (descarta e bloqueia)',
  };
</script>

<svelte:window onkeydown={tecla} />

<div class="w-full px-6 py-5">
  {#if !v || !l}
    <Carregando />
  {:else}
    <div class="mb-4">
      <div class="flex items-center justify-between text-[12px]">
        <a class="link" href="#/campanhas/{v.campanha.id}">← {v.campanha.nome}</a>
        <span class="flex items-center gap-1 text-texto-3">
          <button class="btn btn-fantasma btn-sm" disabled={!v.anterior} onclick={() => ir(`/leads/${v?.anterior}`)} title="Lead anterior (←)">‹ anterior</button>
          <button class="btn btn-fantasma btn-sm" disabled={!v.proximo} onclick={() => ir(`/leads/${v?.proximo}`)} title="Próximo lead (→)">próximo ›</button>
        </span>
      </div>
      <div class="flex flex-wrap items-center gap-3">
        <h1 class="titulo-pagina">{v.nome}</h1>
        <Badge texto={rotulo(ETAPAS_LEAD, l.etapa)} tom={tom(l.etapa)} />
        {#if l.nota !== null}<Badge texto="nota {l.nota}" tom={tomNota(l.nota)} />{/if}
        {#if v.validacao.situacao !== 'pendente'}<Badge texto={SITUACAO_VALIDACAO[v.validacao.situacao] ?? v.validacao.situacao} tom={TOM_VALIDACAO[v.validacao.situacao] ?? 'cinza'} />{/if}
        <span class="text-[12px] text-texto-3">{cnpj(l.cnpj)}</span>
        <span class="flex gap-1">
          <button class="btn btn-fantasma btn-sm" title="Pesquisar a empresa no Google (no seu navegador)" onclick={() => l && v && abrirLink(`https://www.google.com/search?q=${encodeURIComponent(`"${v.nome}" ${l.cidade ?? ''} ${l.uf ?? ''}`.trim())}`)}><Icone nome="busca" tamanho={13} />Google</button>
          <button class="btn btn-fantasma btn-sm" title="Procurar a empresa no Google Maps (no seu navegador)" onclick={() => l && v && abrirLink(`https://www.google.com/maps/search/${encodeURIComponent(`${v.nome} ${l.cidade ?? ''} ${l.uf ?? ''}`.trim())}`)}><Icone nome="mapa" tamanho={13} />Maps</button>
        </span>
      </div>
      <p class="sub">{l.cnae_descricao ?? ''} · {l.cidade ?? ''}{l.uf ? '/' + l.uf : ''} · {v.porte_texto}</p>
    </div>

    <!-- ações -->
    <div class="mb-4 flex flex-wrap gap-2">
      {#if l.etapa === 'mensagens'}
        <button class="btn btn-primario" onclick={() => acao('lead_aprovar', {}, 'Mensagens aprovadas')}><Icone nome="check" tamanho={14} />Aprovar mensagens</button>
      {/if}
      {#if ['novo', 'pesquisado', 'mensagens', 'aprovado', 'contatado'].includes(l.etapa)}
        <button class="btn {l.etapa === 'aprovado' ? 'btn-primario' : ''}" onclick={() => abrirContato()}>Registrar contato</button>
        <button class="btn" onclick={() => { tarefaLigacao = null; roteiro = true; }}>Ligar (roteiro)</button>
      {/if}
      {#if l.etapa !== 'convertido' && l.etapa !== 'descartado'}
        <button class="btn" onclick={abrirPesquisa}><Icone nome="editar" tamanho={13} />{l.resumo === null ? 'Pesquisar eu mesmo' : 'Editar pesquisa'}</button>
      {/if}
      {#if l.etapa === 'pesquisado' && !escrevendo}
        <button class="btn" onclick={() => acao('lead_gerar_mensagens', {}, 'Mensagens pedidas: a IA escreve em seguida')}>{v.mensagens.length ? 'Reescrever mensagens' : 'Gerar mensagens mesmo assim'}</button>
      {/if}
      {#if (l.etapa === 'mensagens' || l.etapa === 'aprovado') && !escrevendo}
        <button class="btn btn-fantasma" onclick={() => acao('lead_gerar_mensagens', {}, 'A IA vai reescrever as mensagens')}>Reescrever com a IA</button>
      {/if}
      {#if podeConverter}
        <button class="btn" onclick={() => { cv = { valor: '', titulo: '', estagio: l?.etapa === 'contatado' ? 'qualificacao' : 'prospeccao' }; converter = true; }}>Converter em oportunidade</button>
      {/if}
      {#if l.etapa === 'descartado' || (l.etapa === 'novo' && l.tentativas >= 3)}
        <button class="btn btn-primario" onclick={() => acao('lead_reprocessar', {}, 'Lead voltou para a fila')}>Voltar para a fila</button>
      {:else if !processando && l.etapa !== 'convertido'}
        <button class="btn btn-fantasma" onclick={() => acao('lead_reprocessar', {}, 'A pesquisa será refeita em seguida')}>Refazer pesquisa</button>
      {/if}
      {#if l.etapa !== 'convertido' && l.etapa !== 'descartado'}
        <button class="btn btn-fantasma ml-auto" onclick={() => { ds = { motivo: '', nao_contatar: false }; descartar = true; }}>Descartar</button>
      {/if}
      {#if l.etapa === 'convertido'}
        {#if l.empresa_id}<a class="btn" href="#/empresas/{l.empresa_id}">Ver empresa</a>{/if}
        {#if l.oportunidade_id}<a class="btn btn-primario" href="#/oportunidades/{l.oportunidade_id}">Ver oportunidade</a>{/if}
      {/if}
    </div>

    {#if perguntarEnvio}
      <div class="mb-4 flex flex-wrap items-center gap-3 rounded-[2px] border border-acento/30 bg-acento-suave px-3 py-2 text-[13px]">
        Enviou a mensagem de {CANAIS[perguntarEnvio]}?
        <button class="btn btn-sm btn-primario" onclick={() => perguntarEnvio && marcarEnviado(perguntarEnvio)}>Sim, registrar envio</button>
        <button class="btn btn-sm" onclick={() => perguntarEnvio && abrirContato(perguntarEnvio)}>Registrar com detalhes</button>
        <button class="btn btn-sm btn-fantasma" onclick={() => (perguntarEnvio = null)}>Agora não</button>
      </div>
    {/if}

    <div class="grid gap-4 lg:grid-cols-[1fr_360px]">
      <div class="min-w-0 space-y-4">
        <!-- raio-x do cliente -->
        {#if !processando}<RaioX {raio} gerando={gerandoRaio} etapa="Analisando a empresa (pode levar um minuto com a IA)…" ongerar={gerarRaio} />{/if}

        <!-- pesquisa -->
        <section class="card">
          <div class="card-titulo">Nota e pesquisa
            {#if l.pesquisado_em}<span class="font-normal text-texto-3">em {dataHora(l.pesquisado_em)}</span>{/if}
          </div>
          <div class="p-4 text-[13px]">
            {#if processando}
              <div class="flex items-center gap-2 text-texto-2"><span class="inline-block h-3 w-3 animate-spin rounded-full border-2 border-borda-forte border-t-acento"></span>
                {l.etapa === 'pesquisando' ? 'Pesquisando na internet e analisando com a IA…' : 'Na fila de pesquisa.'}</div>
              {#if l.erro}<p class="mt-2 text-perigo">Última tentativa falhou: {l.erro}{l.tentativas >= 3 ? ' — a fila desistiu deste lead.' : ''}</p>{/if}
            {:else if l.resumo !== null}
              <p class="leading-relaxed">{l.resumo || 'Sem resumo.'}</p>
              {#if l.pontos?.length}
                <ul class="mt-2 list-disc space-y-0.5 pl-5 text-texto-2">{#each l.pontos as p, i (i)}<li>{p}</li>{/each}</ul>
              {/if}
              <div class="mt-3 grid gap-3 rounded-[2px] bg-superficie-2 px-3 py-2 sm:grid-cols-3">
                <div><div class="rotulo">Nota</div><span class="text-lg font-semibold">{l.nota ?? '—'}</span><span class="text-texto-3"> /100</span></div>
                <div><div class="rotulo">Aderência (IA)</div>{l.aderencia_ia ?? '—'}</div>
                <div><div class="rotulo">Chance (Receita)</div>{l.prioridade}</div>
              </div>
              <p class="mt-1 text-[11px] text-texto-3">{l.aderencia_ia !== null ? 'Nota = 75% aderência avaliada pela IA + 25% chance pelos dados da Receita (contato, porte, idade, capital).' : 'Nota pelos dados da Receita (sem IA) ou dada por você.'}</p>
              {#if l.justificativa}<p class="mt-2"><span class="text-texto-2">Por quê:</span> {l.justificativa}</p>{/if}
              {#if l.servicos_sugeridos?.length}<p class="mt-1"><span class="text-texto-2">Serviços que se aplicam:</span> {l.servicos_sugeridos.join(', ')}</p>{/if}
              {#if l.decisor}<p class="mt-1"><span class="text-texto-2">Quem decide:</span> {l.decisor}</p>{/if}
              {#if l.notas}<p class="mt-2 rounded-[2px] border border-borda px-3 py-2 whitespace-pre-line"><span class="text-texto-2">Suas notas:</span> {l.notas}</p>{/if}
            {:else}
              <p class="text-texto-3">Ainda não pesquisado.</p>
            {/if}
          </div>
        </section>

        <!-- mensagens -->
        <section class="card">
          <div class="card-titulo">Mensagens de primeiro contato</div>
          {#if escrevendo}
            <div class="flex items-center gap-2 p-4 text-[13px] text-texto-2"><span class="inline-block h-3 w-3 animate-spin rounded-full border-2 border-borda-forte border-t-acento"></span>A IA está escrevendo as mensagens…</div>
          {:else}
            {#if !v.mensagens.length}
              <p class="px-4 pt-3 text-[12px] text-texto-3">
                {#if processando}As mensagens são escritas depois da pesquisa — ou escreva a sua agora.
                {:else if l.nota !== null}Nenhuma mensagem gerada (nota abaixo do mínimo, ou campanha sem modelo e sem IA). Escreva abaixo ou use “Gerar mensagens mesmo assim”.
                {:else}Sem mensagens: escreva a sua.{/if}
              </p>
            {/if}
            <div class="flex gap-1 border-b border-borda px-3" role="tablist">
              {#each [...new Set([...v.mensagens.map((m) => m.canal), ...v.campanha.canais])] as k (k)}
                <button role="tab" aria-selected={canal === k} onclick={() => trocarCanal(k)}
                  class="-mb-px flex items-center gap-1.5 border-b-2 px-3 py-2 text-[13px] font-medium {canal === k ? 'border-acento text-acento' : 'border-transparent text-texto-2 hover:text-texto'}">
                  <Icone nome={k === 'ligacao' ? 'telefone' : k} tamanho={14} />{CANAIS[k]}
                  {#if msg(k)?.status === 'enviada'}<span class="text-ok">✓</span>{:else if !msg(k)}<span class="text-texto-3">·</span>{/if}
                </button>
              {/each}
            </div>
            <div class="space-y-2 p-4">
              {#if canal === 'email'}
                <Campo rotulo="Assunto"><input class="input" bind:value={assunto} oninput={() => (editado = true)} /></Campo>
              {/if}
              <textarea class="input font-[inherit] leading-relaxed" rows={canal === 'whatsapp' ? 6 : 14} bind:value={texto} oninput={() => (editado = true)}></textarea>
              <div class="flex flex-wrap items-center gap-2">
                {#if canal === 'whatsapp'}
                  <button class="btn btn-primario" disabled={!numeroWa} onclick={abrirWhatsapp} title={numeroWa ? '' : 'Nenhum celular válido (confira os contatos ao lado)'}><Icone nome="whatsapp" tamanho={14} />Abrir no WhatsApp{numeroWa ? ` (${telefone(numeroWa.slice(2))})` : ''}</button>
                  <span class="text-[11px] {texto.length > 600 ? 'text-alerta' : 'text-texto-3'}">{texto.length} caracteres</span>
                {:else if canal === 'email'}
                  {#if gmailAtivo}
                    <button class="btn btn-primario" disabled={!emailDestino || !msg('email') || editado} title={editado ? 'Salve a mensagem antes' : ''} onclick={enviarGmail}><Icone nome="email" tamanho={14} />Enviar pelo Gmail{emailDestino ? ` (${emailDestino})` : ''}</button>
                    <button class="btn" disabled={!emailDestino} onclick={abrirEmail}>Abrir no e-mail</button>
                  {:else}
                    <button class="btn btn-primario" disabled={!emailDestino} onclick={abrirEmail}><Icone nome="email" tamanho={14} />Abrir no e-mail{emailDestino ? ` (${emailDestino})` : ''}</button>
                  {/if}
                {:else if canal === 'ligacao'}
                  {#each v.links.telefones.slice(0, 3) as t (t)}
                    <button class="btn" onclick={() => abrirLink(`tel:+55${t}`)}><Icone nome="telefone" tamanho={14} />{telefone(t)}</button>
                  {/each}
                {:else if canal === 'visita' && v.links.mapa}
                  <button class="btn" onclick={() => v?.links.mapa && abrirLink(v.links.mapa)}><Icone nome="mapa" tamanho={14} />Ver no mapa</button>
                {/if}
                <button class="btn" onclick={() => copiar(canal === 'email' ? `Assunto: ${assunto}\n\n${texto}` : texto)}><Icone nome="copiar" tamanho={14} />Copiar</button>
                {#if editado}<button class="btn" onclick={salvarMensagem}>{msg(canal) ? 'Salvar alterações' : 'Salvar mensagem'}</button>{/if}
                {#if msg(canal)}
                  <span class="ml-auto text-[11px] text-texto-3">
                    {msg(canal)?.editada ? (msg(canal)?.pela_ia ? 'corrigida por você (a IA aprende com isso)' : 'editada por você') : msg(canal)?.pela_ia ? 'escrita pela IA — corrija à vontade, ela aprende' : 'gerada pelo Eng'} · {msg(canal)?.status === 'enviada' ? `enviada em ${dataHora(msg(canal)?.enviada_em)}` : msg(canal)?.status}
                  </span>
                {/if}
              </div>
            </div>
          {/if}
        </section>

        <!-- linha do tempo -->
        <section class="card">
          <div class="card-titulo">Linha do tempo</div>
          <ul class="divide-y divide-borda">
            {#each v.eventos as e (e.id)}
              <li class="flex gap-3 px-4 py-2 text-[13px]">
                <span class="w-28 shrink-0 text-[11px] text-texto-3">{dataHora(e.criado_em)}</span>
                <span class={e.tipo === 'erro' ? 'text-perigo' : e.tipo === 'contato' ? 'font-medium' : 'text-texto-2'}>{e.descricao}</span>
              </li>
            {:else}
              <li class="px-4 py-3 text-[13px] text-texto-3">Nada ainda.</li>
            {/each}
          </ul>
        </section>
      </div>

      <aside class="space-y-4">
        <ValidacaoContatos leadId={l.id} validacao={v.validacao} site={l.site} redes={l.contatos?.redes ?? []} socio={v.decisor_receita} aoMudar={() => carregar(true)} />

        <section class="card">
          <div class="card-titulo">Dados da Receita</div>
          <dl class="grid grid-cols-[96px_1fr] gap-x-2 gap-y-1 p-4 text-[12px]">
            <dt class="text-texto-2">Razão social</dt><dd>{v.razao_social}</dd>
            <dt class="text-texto-2">CNPJ</dt><dd>{cnpj(l.cnpj)} {l.matriz ? '(matriz)' : '(filial)'}</dd>
            <dt class="text-texto-2">Atividade</dt><dd>{cnae(l.cnae)} {l.cnae_descricao ?? ''}</dd>
            <dt class="text-texto-2">Porte</dt><dd>{v.porte_texto}</dd>
            {#if l.capital_social}<dt class="text-texto-2">Capital</dt><dd>{moeda(l.capital_social)}</dd>{/if}
            <dt class="text-texto-2">Abertura</dt><dd>{data(l.data_abertura)}</dd>
            <dt class="text-texto-2">Endereço</dt><dd>{l.endereco ?? '—'}{l.bairro ? ` — ${l.bairro}` : ''}<br />{l.cidade ?? ''}{l.uf ? '/' + l.uf : ''} {l.cep ? cep(l.cep) : ''}</dd>
            {#if l.socios?.length}
              <dt class="text-texto-2">Sócios</dt><dd>{#each l.socios.slice(0, 6) as s (s.nome)}<div>{s.nome}</div>{/each}</dd>
            {/if}
          </dl>
        </section>

        {#if v.fontes.length}
          <section class="card">
            <div class="card-titulo">Fontes consultadas</div>
            <ul class="divide-y divide-borda text-[12px]">
              {#each v.fontes as f, i (f.id)}
                <li class="px-4 py-2">
                  <div class="flex items-start gap-2">
                    <span class="font-mono text-texto-3">[{i + 1}]</span>
                    <div class="min-w-0 flex-1">
                      <button class="link block truncate text-left" onclick={() => abrirLink(f.url)} title={f.url}>{f.titulo || f.url}</button>
                      <span class="text-[11px] text-texto-3">{f.tipo === 'busca' ? 'resultado de busca' : f.tipo === 'rede_social' ? 'rede social' : 'site'}</span>
                      {#if f.texto}
                        <button class="ml-2 text-[11px] text-acento" onclick={() => (fonteAberta = fonteAberta === f.id ? null : f.id)}>{fonteAberta === f.id ? 'esconder texto' : 'ver texto lido'}</button>
                        {#if fonteAberta === f.id}<p class="mt-1 max-h-60 overflow-y-auto whitespace-pre-line text-texto-2">{f.texto}</p>{/if}
                      {/if}
                    </div>
                  </div>
                </li>
              {/each}
            </ul>
          </section>
        {/if}
      </aside>
    </div>
  {/if}
</div>

<FormModal bind:aberto={contato} titulo="Registrar contato" largura="max-w-md" form={formRegistrarContato} rotulo="Registrar" classe="">
  <div class="space-y-3">
    <Campo rotulo="Canal">
      <select class="input" bind:value={ct.canal}>{#each entradas(CANAIS) as [k, t] (k)}<option value={k}>{t}</option>{/each}</select>
    </Campo>
    <Campo rotulo="Resultado">
      <select class="input" bind:value={ct.resultado}>{#each Object.entries(rotuloResultado) as [k, t] (k)}<option value={k}>{t}</option>{/each}</select>
    </Campo>
    {#if ct.resultado === 'retornar'}
      <Campo rotulo="Retornar em" dica="Vira tarefa na agenda"><input class="input" type="date" bind:value={ct.retornar_em} /></Campo>
    {:else if ct.resultado === 'interessado'}
      <p class="text-[12px] text-texto-2">O Eng cria a tarefa de converter em oportunidade para hoje.</p>
    {/if}
    <Campo rotulo="Observação"><textarea class="input" rows="2" bind:value={ct.descricao} placeholder="Ex.: falou com a Maria, pediu proposta até sexta"></textarea></Campo>
  </div>
</FormModal>

<FormModal bind:aberto={descartar} titulo="Descartar lead" largura="max-w-md" form={formConfirmarDescarte} rotulo="Descartar" tom="perigo" classe="">
  <div class="space-y-3">
    <Campo rotulo="Motivo"><input class="input" bind:value={ds.motivo} placeholder="Ex.: não atua mais no setor" /></Campo>
    <label class="flex items-start gap-2 text-[13px]"><input type="checkbox" class="mt-0.5" bind:checked={ds.nao_contatar} /> Pediu para não ser contatado — nunca mais entra em campanhas</label>
  </div>
</FormModal>

<FormModal bind:aberto={converter} titulo="Converter em oportunidade" largura="max-w-md" form={formConfirmarConversao} rotulo="Converter" classe="">
  <div class="space-y-3 text-[13px]">
    <p class="text-texto-2">Cadastra a empresa (com os dados da Receita e os sócios como contatos), cria a oportunidade no funil e anota o resumo da pesquisa na linha do tempo.</p>
    <Campo rotulo="Título da oportunidade" dica="Vazio = serviço da campanha — nome da empresa"><input class="input" bind:value={cv.titulo} /></Campo>
    <Campo rotulo="Valor estimado (R$)"><input class="input" bind:value={cv.valor} placeholder="0,00" /></Campo>
    <Campo rotulo="Estágio">
      <select class="input" bind:value={cv.estagio}>
        {#each ['prospeccao', 'qualificacao', 'proposta', 'negociacao'] as k (k)}<option value={k}>{ESTAGIOS[k]}</option>{/each}
      </select>
    </Campo>
  </div>
</FormModal>

<FormModal bind:aberto={pesquisa} titulo="Pesquisa (feita por você)" form={formSalvarPesquisa} rotulo="Salvar pesquisa" classe="">
  <div class="grade-form">
    <Campo rotulo="Site" classe="inteiro"><input class="input" bind:value={pq.site} placeholder="https://" /></Campo>
    <Campo rotulo="Resumo da empresa" classe="inteiro"><textarea class="input" rows="3" bind:value={pq.resumo} placeholder="O que faz, tamanho, o que viu no site/Google Maps"></textarea></Campo>
    <Campo rotulo="Suas notas" classe="inteiro"><textarea class="input" rows="2" bind:value={pq.notas} placeholder="Ex.: o dono atende à tarde; já tem fornecedor de laudo"></textarea></Campo>
    <Campo rotulo="Nota (0–100)" dica="Chance de precisar do serviço"><input class="input" type="number" min="0" max="100" bind:value={pq.nota} /></Campo>
    <Campo rotulo="Quem decide"><input class="input" bind:value={pq.decisor} placeholder="Nome e cargo" /></Campo>
    <Campo rotulo="Telefones" dica="Um por linha"><textarea class="input" rows="2" bind:value={pq.telefones}></textarea></Campo>
    <Campo rotulo="WhatsApp" dica="Um por linha"><textarea class="input" rows="2" bind:value={pq.whatsapp}></textarea></Campo>
    <Campo rotulo="E-mails" classe="inteiro" dica="Um por linha"><textarea class="input" rows="2" bind:value={pq.emails}></textarea></Campo>
  </div>
</FormModal>

<RoteiroLigacao bind:aberto={roteiro} leadId={id} tarefaId={tarefaLigacao} onfeito={() => carregar()} />
