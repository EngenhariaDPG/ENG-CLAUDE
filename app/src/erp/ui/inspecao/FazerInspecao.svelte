<script lang="ts" module>
  import type { ComecoInspecao as Comeco, NovaInspecao as Nova } from '../../gerado/api';

  /** A correção de uma inspeção já registrada (F15-R05). */
  export interface Correcao {
    /** a versão de agora (as respostas, as assinaturas, as pendências fora do checklist) */
    nova: Nova;
    /** o equipamento, as pendências que a inspeção respondeu e o modelo */
    comeco: Comeco;
    /** a data não muda (a inspeção que já está no ERP) */
    dataFixa: boolean;
    /** guarda a versão nova */
    salvar: (nova: Nova) => Promise<void>;
  }
</script>

<script lang="ts">
  // A tela da inspeção (fase 8: F8-R04 e F8-R05), a mesma no Eng ERP e no Eng Campo (celular):
  //   1. as pendências abertas, cada uma com "Corrigido" ou "Ainda pendente", a nota e a foto nova;
  //   2. o checklist (o do equipamento ou, na primeira vez, o modelo do tipo): responder, anotar,
  //      fotografar, mudar de ordem, tirar e acrescentar itens;
  //   3. "Concluir a inspeção": registra (com um `uuid`, a sincronia não duplica) e o ERP gera o PDF.
  // O rascunho fica guardado neste aparelho enquanto a inspeção não termina (sair da tela não perde nada).
  // Fase 11 (F11-R05): as perguntas pelas seções do modelo, com o formato de cada uma; as assinaturas pedidas pelo
  // modelo, com o dedo; o "Concluir" espera as respostas, as fotos obrigatórias e as assinaturas obrigatórias.
  // Fase 18 (F18-R01): cada pendência diz quem resolve (o dono do equipamento ou a obra): a da pergunta não conforme
  // (com o padrão do modelo), a fora do checklist e a da última visita (o RT troca com um toque).
  // Fase 14 (F14-R02): "Acrescentar pendência" abre a pendência fora do checklist, com a categoria; o "Concluir" espera
  // o texto de cada uma.
  // Fase 15 (F15-R05): a mesma tela corrige a inspeção já registrada (`correcao`): começa pelas respostas dela, guarda
  // o rascunho à parte e, no fim, entrega a versão nova a quem chamou (a data da inspeção do ERP não muda).
  // Fase 16 (F16-R04): a inspeção começa pelas "Pendências da última visita" (todas as abertas, da mais nova para a
  // mais antiga, com a observação e as fotos de quando abriram); o "Concluir" espera a resposta de cada uma.
  import { onMount } from 'svelte';
  import type { ComecoInspecao, FotoInspecao, InspecaoCompleta, NovaInspecao, RespostaPendencia } from '../../gerado/api';
  import { data as dataBr, hojeISO } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import ItemInspecao, { type ItemRespondidoTela } from './ItemInspecao.svelte';
  import AssinaturaComDedo, { type AssinaturaTela } from './AssinaturaComDedo.svelte';
  import PendenciaForaDoChecklist, { type ForaDoChecklistTela } from './PendenciaForaDoChecklist.svelte';
  import EscolherResponsavel from './EscolherResponsavel.svelte';
  import { faltaFoto, trocaDeResponsavel } from './formato';
  import { novoUuid, reduzirFoto, type ServicoInspecao } from './servico';

  let { equipamento, servico, onconcluida, correcao, aviso }: {
    equipamento: number; servico: ServicoInspecao; onconcluida: (i: InspecaoCompleta) => void; correcao?: Correcao;
    /** um aviso sobre as pendências (F16-R04: no celular, a última inspeção que ainda espera a importação) */
    aviso?: string | null;
  } = $props();

  /** O rascunho guardado no aparelho. */
  interface Rascunho {
    uuid: string;
    data: string;
    itens: ItemRespondidoTela[];
    pendencias: (RespostaPendencia & { respondida: boolean })[];
    observacoes: string;
    /** as assinaturas pedidas pelo modelo (F11-R05; o rascunho antigo não tem) */
    assinaturas?: AssinaturaTela[];
    /** as pendências fora do checklist (F14-R02; o rascunho antigo não tem) */
    fora?: ForaDoChecklistTela[];
  }
  // o rascunho da correção fica à parte do da inspeção nova do equipamento
  const CHAVE = $derived(correcao ? `eng-inspecao-correcao-${correcao.nova.uuid}` : `eng-inspecao-rascunho-${equipamento}`);
  let comeco = $state<ComecoInspecao | null>(null);
  let r = $state<Rascunho | null>(null);
  let fotos = $state<Record<string, string>>({});
  let enviando = $state(false);

  onMount(async () => {
    try {
      comeco = correcao?.comeco ?? (await servico.comecar(equipamento));
      let guardado: Rascunho | null = null;
      try {
        guardado = JSON.parse(localStorage.getItem(CHAVE) ?? 'null');
      } catch {
        guardado = null;
      }
      r = guardado ?? (correcao ? daCorrecao(correcao) : {
        uuid: novoUuid(), data: hojeISO(), observacoes: '',
        // a pergunta leva a definição dela (o formato, a faixa, a seção…) e começa sem resposta
        itens: comeco.checklist.map((c) => ({ ...c, resposta: null, valor: null, observacao: null, fotos: [] })),
        assinaturas: (comeco.modelo?.assinaturas ?? []).map((a) => ({ papel: a.papel, obrigatoria: a.obrigatoria, nome: '', cargo: null, imagem: null })),
        // F16-R04: a mais nova primeiro
        pendencias: [...comeco.pendencias].sort((a, b) => b.aberta_em.localeCompare(a.aberta_em))
          .map((p) => ({ pendencia_id: p.id, corrigida: false, observacao: null, fotos: [], respondida: false, responsavel: p.responsavel ?? 'dono' })),
      });
      r.assinaturas ??= [];
      r.fora ??= [];
      // as fotos do rascunho e as de quando cada pendência abriu (F16-R04)
      const deQuandoAbriram = comeco.pendencias.flatMap((p) => p.historico[0]?.fotos ?? []);
      for (const f of [...r.itens.flatMap((i) => i.fotos), ...r.pendencias.flatMap((p) => p.fotos), ...r.fora.flatMap((p) => p.fotos), ...r.assinaturas.flatMap((a) => (a.imagem ? [a.imagem] : [])), ...deQuandoAbriram]) {
        servico.verFoto(f).then((u) => (fotos[f.sha256] = u), () => {});
      }
    } catch (e) {
      toast.erro(e instanceof Error ? e.message : String(e));
    }
  });
  /** O rascunho da correção: as respostas, as respostas às pendências, as assinaturas e as fora do checklist dela. */
  function daCorrecao(c: Correcao): Rascunho {
    const n = c.nova;
    const feitas = new Map((n.assinaturas ?? []).map((a) => [a.papel, a]));
    // as assinaturas pedidas pelo modelo, com o desenho que já tinham (e as que o modelo não pede mais)
    const pedidas = (c.comeco.modelo?.assinaturas ?? []).map((a) => {
      const f = feitas.get(a.papel);
      return { papel: a.papel, obrigatoria: a.obrigatoria, nome: f?.nome ?? '', cargo: f?.cargo ?? null, imagem: f?.imagem ?? null };
    });
    const sobra = (n.assinaturas ?? []).filter((a) => !pedidas.some((p) => p.papel === a.papel))
      .map((a) => ({ papel: a.papel, obrigatoria: false, nome: a.nome, cargo: a.cargo ?? null, imagem: a.imagem }));
    return {
      uuid: n.uuid, data: n.data, observacoes: n.observacoes ?? '',
      itens: n.itens.map((i) => ({ ...i })),
      pendencias: c.comeco.pendencias.map((p) => {
        const resp = n.pendencias.find((x) => x.pendencia_id === p.id);
        return resp ? { ...resp, respondida: true, responsavel: resp.responsavel ?? p.responsavel ?? 'dono' }
          : { pendencia_id: p.id, corrigida: false, observacao: null, fotos: [], respondida: false, responsavel: p.responsavel ?? 'dono' };
      }),
      assinaturas: [...pedidas, ...sobra],
      fora: (n.fora_do_checklist ?? []).map((p) => ({ texto: p.texto, categoria: p.categoria ?? null, nova: false, observacao: p.observacao ?? null, fotos: p.fotos ?? [], responsavel: p.responsavel ?? 'dono' })),
    };
  }
  // guarda o rascunho a cada mudança
  $effect(() => {
    if (!r) return;
    const texto = JSON.stringify(r);
    try {
      localStorage.setItem(CHAVE, texto);
    } catch {
      /* sem armazenamento: o rascunho vive só na tela */
    }
  });

  function mover(k: number, d: -1 | 1) {
    if (!r) return;
    const l = [...r.itens];
    [l[k], l[k + d]] = [l[k + d], l[k]];
    r.itens = l;
  }
  const faltam = $derived(r ? r.itens.filter((i) => !i.resposta).length : 0);
  // F11-R05: as fotos obrigatórias e as assinaturas obrigatórias que ainda faltam
  const faltamFotos = $derived(r ? r.itens.filter(faltaFoto).length : 0);
  const faltamAssinaturas = $derived(r ? (r.assinaturas ?? []).filter((a) => a.obrigatoria && !a.imagem).length : 0);
  // F14-R02: a pendência fora do checklist sem texto
  const faltamTextos = $derived(r ? (r.fora ?? []).filter((p) => !p.texto.trim()).length : 0);
  // F16-R04: a pendência da última visita sem a resposta (corrigido ou ainda pendente)
  const faltamPendencias = $derived(r ? r.pendencias.filter((p) => !p.respondida).length : 0);
  /** as categorias para a pendência fora do checklist: as seções do checklist, na ordem */
  const categorias = $derived([...new Set((r?.itens ?? []).map((i) => i.secao?.trim()).filter((s): s is string => !!s))]);
  /** O que ainda trava o "Concluir", em texto (vazio = pode concluir). */
  const pendente = $derived(
    [faltam && `${faltam} resposta(s)`, faltamFotos && `${faltamFotos} foto(s)`, faltamAssinaturas && `${faltamAssinaturas} assinatura(s)`, faltamTextos && `${faltamTextos} texto(s) de pendência`, faltamPendencias && `${faltamPendencias} pendência(s) da última visita`].filter(Boolean).join(', '),
  );
  /** A seção muda: o subtítulo aparece quando a seção é diferente da pergunta de cima. */
  const secaoNova = (k: number) => !!r?.itens[k].secao && r.itens[k].secao !== r.itens[k - 1]?.secao;
  const textoDa = (id: number) => comeco?.pendencias.find((p) => p.id === id);

  async function fotoDaPendencia(k: number, lista: FileList | null) {
    if (!r || !lista?.length) return;
    for (const arq of Array.from(lista)) {
      const conteudo = await reduzirFoto(arq);
      const f: FotoInspecao = await servico.guardarFoto('foto.jpg', conteudo);
      fotos[f.sha256] = conteudo;
      r.pendencias[k].fotos = [...r.pendencias[k].fotos, f];
    }
  }

  async function concluir() {
    if (!r || pendente) return;
    enviando = true;
    try {
      const dados: NovaInspecao = {
        uuid: r.uuid, equipamento_id: equipamento, data: r.data, observacoes: r.observacoes || null,
        itens: r.itens.map((i) => ({ ...i, resposta: i.resposta! })),
        // F18-R01: o responsável vai só quando o RT trocou (o servidor guarda a troca)
        pendencias: r.pendencias.filter((p) => p.respondida).map(({ respondida: _, ...p }) => ({
          ...p, responsavel: trocaDeResponsavel(p.responsavel, textoDa(p.pendencia_id)?.responsavel),
        })),
        // as assinaturas feitas (a não obrigatória sem desenho fica de fora) e o modelo seguido
        assinaturas: (r.assinaturas ?? []).filter((a) => a.imagem).map((a) => ({ papel: a.papel, nome: a.nome.trim(), cargo: a.cargo, imagem: a.imagem! })),
        modelo_id: comeco?.modelo?.id ?? null,
        // F14-R02: a categoria vazia (ou a nova sem nome) fica de fora
        fora_do_checklist: (r.fora ?? []).map((p) => ({ texto: p.texto.trim(), categoria: p.categoria?.trim() || null, observacao: p.observacao, fotos: p.fotos, responsavel: p.responsavel ?? 'dono' })),
      };
      // F15-R05: a correção entrega a versão nova a quem chamou
      const i = correcao ? (await correcao.salvar(dados), { resumo: { codigo: '', data: dados.data } } as unknown as InspecaoCompleta) : await servico.registrar(dados);
      try {
        localStorage.removeItem(CHAVE);
      } catch {
        /* nada a limpar */
      }
      toast.ok(correcao ? 'Correção guardada' : `Inspeção ${i.resumo.codigo} registrada`);
      onconcluida(i);
    } catch (e) {
      toast.erro(e instanceof Error ? e.message : String(e));
    } finally {
      enviando = false;
    }
  }
</script>

{#if !comeco || !r}
  <Carregando />
{:else}
  <div class="mx-auto max-w-2xl space-y-4" data-fazer-inspecao>
    <div>
      <h1 class="t-pagina font-semibold">{comeco.equipamento.identificacao}</h1>
      <p class="t-legenda text-texto-2">{comeco.equipamento.obra_nome}{comeco.equipamento.construtora ? ` · ${comeco.equipamento.construtora}` : ''} · {comeco.equipamento.parceiro_nome}</p>
      <label class="mt-2 flex items-center gap-2 t-legenda">Data da inspeção <input class="input w-44" type="date" bind:value={r.data} disabled={correcao?.dataFixa} /></label>
      {#if correcao}<p class="mt-1 t-legenda text-alerta" data-modo-correcao>Correção da inspeção: mude o que precisar e salve.</p>{/if}
    </div>

    {#if aviso}<p class="t-cartao t-legenda text-alerta" data-aviso-pendencias>{aviso}</p>{/if}
    {#if r.pendencias.length}
      <!-- F16-R04: o primeiro passo é conferir o que ficou da última visita -->
      <section class="space-y-2" data-pendencias-abertas>
        <h2 class="font-semibold">Pendências da última visita ({r.pendencias.length})</h2>
        <p class="t-legenda text-texto-2">Confira cada uma antes do checklist: corrigido ou ainda pendente.</p>
        {#each r.pendencias as p, k (p.pendencia_id)}
          {@const info = textoDa(p.pendencia_id)}
          {@const abriu = info?.historico[0]}
          <div class="t-cartao space-y-2 {p.respondida ? '' : 'border-alerta'}" data-pendencia={p.pendencia_id}>
            <p class="t-texto font-medium">{info?.texto}</p>
            <p class="t-legenda text-texto-3">Aberta em {info ? dataBr(info.aberta_em) : ''}{info && info.historico.length > 1 ? ` · ainda pendente em ${info.historico.length - 1} visita(s)` : ''}</p>
            {#if abriu?.observacao}<p class="t-legenda text-texto-2" data-observacao-de-quando-abriu>{abriu.observacao}</p>{/if}
            {#if abriu?.fotos.some((f) => fotos[f.sha256])}
              <div class="flex flex-wrap gap-2">
                {#each abriu.fotos as f (f.sha256)}{#if fotos[f.sha256]}<img class="h-16 w-16 rounded-[2px] object-cover opacity-90" src={fotos[f.sha256]} alt="Foto de quando a pendência abriu" />{/if}{/each}
              </div>
            {/if}
            <div class="grid grid-cols-2 gap-2">
              <button class="btn min-h-11 justify-center" class:font-semibold={p.respondida && p.corrigida} aria-pressed={p.respondida && p.corrigida}
                data-corrigido onclick={() => { p.respondida = true; p.corrigida = true; }}>Corrigido</button>
              <button class="btn min-h-11 justify-center" class:font-semibold={p.respondida && !p.corrigida} aria-pressed={p.respondida && !p.corrigida}
                data-ainda-pendente onclick={() => { p.respondida = true; p.corrigida = false; }}>Ainda pendente</button>
            </div>
            <EscolherResponsavel bind:valor={p.responsavel} dono={comeco.equipamento.parceiro_nome} />
            <textarea class="input w-full" rows="2" placeholder="Observação" value={p.observacao ?? ''} oninput={(e) => (p.observacao = e.currentTarget.value || null)}></textarea>
            <div class="flex flex-wrap gap-2">
              {#each p.fotos as f (f.sha256)}{#if fotos[f.sha256]}<img class="h-16 w-16 rounded-[2px] object-cover" src={fotos[f.sha256]} alt="Foto da pendência" />{/if}{/each}
              <label class="btn min-h-11 cursor-pointer">Foto nova<input class="hidden" type="file" accept="image/*" capture="environment" onchange={(e) => fotoDaPendencia(k, e.currentTarget.files)} /></label>
            </div>
          </div>
        {/each}
      </section>
    {/if}

    <section class="space-y-2">
      <h2 class="font-semibold">Checklist</h2>
      <ol class="space-y-2">
        {#each r.itens as _, k (r.itens[k].id + k)}
          {#if secaoNova(k)}<li class="pt-2 t-legenda font-semibold uppercase tracking-wide text-acento" data-secao-inspecao>{r.itens[k].secao}</li>{/if}
          <ItemInspecao bind:item={r.itens[k]} numero={k + 1} {servico} bind:fotos dono={comeco.equipamento.parceiro_nome}
            onsubir={k > 0 ? () => mover(k, -1) : undefined} ondescer={k < r.itens.length - 1 ? () => mover(k, 1) : undefined}
            ontirar={() => r && (r.itens = r.itens.filter((_, j) => j !== k))} />
        {/each}
      </ol>
      <button class="btn min-h-11 w-full justify-center" data-acrescentar-item
        onclick={() => r && (r.itens = [...r.itens, { id: '', texto: '', resposta: null, observacao: null, fotos: [] }])}>Acrescentar item</button>
    </section>

    <!-- F14-R02: o que o checklist não pergunta -->
    <section class="space-y-2" data-pendencias-fora>
      <h2 class="font-semibold">Pendências fora do checklist</h2>
      {#each r.fora ?? [] as _, k (k)}
        <PendenciaForaDoChecklist bind:pendencia={r.fora![k]} {categorias} {servico} bind:fotos dono={comeco.equipamento.parceiro_nome} ontirar={() => r && (r.fora = (r.fora ?? []).filter((_, j) => j !== k))} />
      {/each}
      <button class="btn min-h-11 w-full justify-center" data-acrescentar-pendencia
        onclick={() => r && (r.fora = [...(r.fora ?? []), { texto: '', categoria: null, nova: false, observacao: null, fotos: [], responsavel: 'dono' }])}>Acrescentar pendência</button>
    </section>

    <textarea class="input w-full" rows="3" placeholder="Observações gerais (vão no relatório)" bind:value={r.observacoes}></textarea>
    {#if r.assinaturas?.length}
      <section class="space-y-2" data-assinaturas>
        <h2 class="font-semibold">Assinaturas</h2>
        {#each r.assinaturas as _, k (k)}
          <AssinaturaComDedo bind:assinatura={r.assinaturas[k]} {servico} bind:imagens={fotos} />
        {/each}
      </section>
    {/if}
    <button class="btn btn-primario min-h-12 w-full justify-center" disabled={!!pendente || enviando || !r.itens.length} data-concluir onclick={concluir}>
      {enviando ? 'Registrando…' : pendente ? `Faltam ${pendente}` : correcao ? 'Salvar a correção' : 'Concluir a inspeção'}
    </button>
  </div>
{/if}
