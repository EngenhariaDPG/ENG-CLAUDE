<script lang="ts">
  // A ficha do equipamento no celular (fase 8): a obra e o prazo, "Fazer a inspeção" (F8-R04) e, sem
  // internet, as mudanças da rua (F8-R12): levar para outra obra, marcar a saída, corrigir a ficha e a obra.
  // Os arquivos do equipamento (F8-R14): os do ERP abrem sem internet; o anexo novo vai na sincronia.
  // Tudo que muda aqui vira mudança na fila e espera a importação no ERP ("Vindos do celular").
  // Fase 15 (F15-R04): "Corrigir" fica no alto, sempre à vista, e troca também o dono. O equipamento novo que ainda
  // não foi enviado é corrigido na própria fila.
  // Fase 16 (F16-R01): o histórico (as inspeções e os laudos do ERP, do mais novo ao mais velho), com o PDF de cada um.
  import type { DadosObra } from '../erp/gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import { toast } from '$lib/toast.svelte';
  import { SITUACAO } from '../erp/telas/equipamentos/comum';
  import { rotuloTipo } from '../erp/telas/documentos/comum';
  import FormObra from './FormObra.svelte';
  import { abrirArquivo, textoDoErro } from './nativo';
  import { anexar, campo, corrigirNaFila, documentoDoHistorico, equipamento, lerArquivo, mudar, novaNaFila, visao } from './nucleo.svelte';
  import { historicoDo, nomeDoItem } from './historico';
  import { idProvisorio, resolvedor } from './visao';

  let { id, oninspecionar }: { id: number; oninspecionar: (id: number) => void } = $props();

  const v = $derived(visao());
  const e = $derived(equipamento(id));
  const pendente = $derived(v.pendentes.has(id));
  const hoje = new Date().toLocaleDateString('sv-SE');
  /** O formulário aberto: nenhum, levar para outra obra, saída, corrigir o equipamento, corrigir a obra, anexar. */
  let aberto = $state<'' | 'ida' | 'saida' | 'corrigir' | 'obra' | 'anexo'>('');
  let obraEscolhida = $state('');
  let obraNova = $state<DadosObra>(obraVazia());
  let data = $state(hoje);
  let correcao = $state({ identificacao: '', fabricante: '', modelo: '', numero_serie: '', capacidade: '', observacoes: '', cliente: '' });
  let obraCorrigida = $state<DadosObra>(obraVazia());
  let anexo = $state<{ tipo: string; titulo: string; arquivo: File | null }>({ tipo: 'art', titulo: '', arquivo: null });

  function obraVazia(): DadosObra {
    return { nome: '', endereco: null, cidade: null, uf: null, construtora: null, contato_nome: null, contato_telefone: null, observacoes: null };
  }
  const ou = (t: string) => (t.trim() ? t.trim() : null);

  function abrir(f: typeof aberto) {
    aberto = aberto === f ? '' : f;
    data = hoje;
    if (f === 'corrigir' && e) {
      const d = e.dados;
      correcao = { identificacao: d.identificacao, fabricante: d.fabricante ?? '', modelo: d.modelo ?? '', numero_serie: d.numero_serie ?? '', capacidade: d.capacidade ?? '', observacoes: d.observacoes ?? '', cliente: String(e.resumo.parceiro_id) };
    }
    if (f === 'obra' && e?.obra) obraCorrigida = $state.snapshot(e.obra) as DadosObra;
  }

  async function guardar(f: () => Promise<void>, aviso: string) {
    try {
      await f();
      toast.ok(aviso);
      aberto = '';
    } catch (x) {
      toast.erro(textoDoErro(x));
    }
  }

  const levar = () => guardar(async () => {
    let obra = Number(obraEscolhida);
    if (obraEscolhida === 'nova') {
      obra = idProvisorio();
      await mudar({ tipo: 'obra_nova', dados: { local_id: obra, obra: $state.snapshot(obraNova) } });
    }
    await mudar({ tipo: 'ida', dados: { equipamento: id, obra, liberacao_inicial: data } });
  }, 'Ida para a obra guardada no celular');

  const sair = () => guardar(() => mudar({ tipo: 'saida', dados: { equipamento: id, saida: data } }), 'Saída guardada no celular');

  /** A correção da ficha (F8-R12) e do dono (F15-R04): o equipamento novo da fila muda lá; o do ERP vira mudança. */
  const corrigir = () => guardar(async () => {
    const ficha = {
      identificacao: correcao.identificacao.trim(), fabricante: ou(correcao.fabricante), modelo: ou(correcao.modelo),
      numero_serie: ou(correcao.numero_serie), capacidade: ou(correcao.capacidade), observacoes: ou(correcao.observacoes),
    };
    const dono = Number(correcao.cliente);
    const naFila = id < 0 ? novaNaFila(id) : undefined;
    if (naFila?.mudanca.tipo === 'equipamento_novo') {
      const antes = naFila.mudanca.dados.equipamento;
      if (await corrigirNaFila(naFila.uuid, { tipo: 'equipamento_novo', dados: { local_id: id, equipamento: { ...antes, ...ficha, cliente: dono } } })) return;
    }
    await mudar({ tipo: 'equipamento_editado', dados: { equipamento: id, dados: { ...ficha, cliente: dono !== e?.resumo.parceiro_id ? dono : null } } });
  }, 'Correção guardada no celular');

  const corrigirObra = () => guardar(() => mudar({ tipo: 'obra_editada', dados: { obra: e!.resumo.obra_id!, dados: $state.snapshot(obraCorrigida) } }),
    'Correção da obra guardada no celular');

  /** O arquivo escolhido em base64 (sem o prefixo `data:`). */
  const base64 = (f: File) => new Promise<string>((ok, falha) => {
    const r = new FileReader();
    r.onload = () => ok(String(r.result).split(',', 2)[1] ?? '');
    r.onerror = () => falha(r.error);
    r.readAsDataURL(f);
  });

  const anexarAgora = () => guardar(async () => {
    const f = anexo.arquivo!;
    if (f.size > 30 * 1024 * 1024) throw new Error('Arquivo grande demais (até 30 MB)');
    await anexar(id, anexo.tipo, anexo.titulo.trim() || f.name, f.name, f.type || 'application/octet-stream', await base64(f));
    anexo = { tipo: 'art', titulo: '', arquivo: null };
  }, 'Arquivo guardado no celular: vai para o ERP na sincronia');

  // os arquivos do ERP deste equipamento (pelo id do ERP) e os anexos do celular que ainda esperam
  const doErp = $derived((campo.dados?.arquivos ?? []).filter((a) => a.equipamento_id === resolvedor(campo.dados)(id)));
  const doCelular = $derived(campo.mudancas.filter((m) => m.mudanca.tipo === 'arquivo' && m.mudanca.dados.equipamento === id && m.anexo));

  // o histórico deste equipamento no ERP (F16-R01): já vem do mais novo ao mais velho
  const historico = $derived(historicoDo(campo.dados, id));

  /** Abre o PDF do histórico: guardado no celular ou, na primeira vez, baixado do ERP. */
  async function abrirDoHistorico(revisao: number) {
    try {
      const a = await documentoDoHistorico(revisao);
      await abrirArquivo(a.nome, a.tipo, a.conteudo);
    } catch (x) {
      toast.erro(textoDoErro(x));
    }
  }

  async function abrirGuardado(chave: string) {
    try {
      const a = await lerArquivo(chave);
      if (!a) throw new Error('O arquivo ainda não está no celular: sincronize no Wi-Fi do escritório');
      await abrirArquivo(a.nome, a.tipo, a.conteudo);
    } catch (x) {
      toast.erro(textoDoErro(x));
    }
  }
</script>

{#if e}
  {@const s = e.resumo.situacao}
  <section class="space-y-3" data-ficha-equipamento={id}>
    <div>
      <div class="flex items-start justify-between gap-2">
        <h1 class="t-pagina font-semibold">{e.resumo.identificacao}</h1>
        <!-- F15-R04: a correção sempre à vista, no alto -->
        <button class="btn min-h-11 shrink-0" aria-pressed={aberto === 'corrigir'} onclick={() => abrir('corrigir')} data-abrir-corrigir>Corrigir</button>
      </div>
      <p class="t-legenda text-texto-2">{e.resumo.tipo_nome} · {e.resumo.parceiro_nome}{e.resumo.codigo !== 'novo' ? ` · ${e.resumo.codigo}` : ''}</p>
      <p class="mt-1 t-texto">{e.obra ? e.obra.nome : 'Fora de obra'}{e.obra?.construtora ? ` · ${e.obra.construtora}` : ''}</p>
      {#if e.resumo.liberacao_inicial}<p class="t-legenda text-texto-3">Liberação inicial em {dataBr(e.resumo.liberacao_inicial)}{e.resumo.proxima ? ` · próxima inspeção ${dataBr(e.resumo.proxima)}` : ''}</p>{/if}
      <div class="mt-1 flex flex-wrap gap-1">
        {#if s}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA[SITUACAO[s][1]]}">{SITUACAO[s][0]}</span>{/if}
        {#if pendente}<span class="rounded-[2px] border px-1.5 t-legenda {CLASSE_ETIQUETA.amarelo}" data-pendente>com mudança para o ERP</span>{/if}
      </div>
    </div>

    <button class="btn btn-primario min-h-12 w-full justify-center" disabled={!e.obra} onclick={() => oninspecionar(id)} data-inspecionar>
      {e.obra ? 'Fazer a inspeção' : 'Leve a uma obra para inspecionar'}</button>

    <div class="grid grid-cols-2 gap-2">
      <button class="btn min-h-11 justify-center" onclick={() => abrir('ida')} data-abrir-ida>{e.obra ? 'Outra obra' : 'Levar a uma obra'}</button>
      <button class="btn min-h-11 justify-center" disabled={!e.obra} onclick={() => abrir('saida')} data-abrir-saida>Saída da obra</button>
      <button class="col-span-2 btn min-h-11 justify-center" disabled={!e.obra} onclick={() => abrir('obra')} data-abrir-obra>Corrigir a obra</button>
    </div>

    {#if aberto === 'ida'}
      <div class="t-cartao space-y-2" data-form-ida>
        <select class="input w-full" bind:value={obraEscolhida} data-ida-obra>
          <option value="" disabled>Escolha a obra</option>
          {#each v.obras.filter((o) => o.id !== e.resumo.obra_id) as o (o.id)}<option value={String(o.id)}>{o.dados.nome}{o.id < 0 ? ' (nova)' : ''}</option>{/each}
          <option value="nova">Obra nova…</option>
        </select>
        {#if obraEscolhida === 'nova'}<FormObra bind:dados={obraNova} embutida />{/if}
        <label class="block t-legenda text-texto-2">Liberação inicial na obra
          <input class="input mt-1 w-full" type="date" bind:value={data} max={hoje} data-ida-liberacao /></label>
        <button class="btn btn-primario min-h-11 w-full justify-center" disabled={!obraEscolhida || (obraEscolhida === 'nova' && !obraNova.nome.trim())} onclick={levar} data-salvar-ida>Salvar no celular</button>
      </div>
    {:else if aberto === 'saida'}
      <div class="t-cartao space-y-2" data-form-saida>
        <label class="block t-legenda text-texto-2">Dia da saída da obra
          <input class="input mt-1 w-full" type="date" bind:value={data} max={hoje} /></label>
        <button class="btn btn-primario min-h-11 w-full justify-center" onclick={sair} data-salvar-saida>Salvar no celular</button>
      </div>
    {:else if aberto === 'corrigir'}
      <div class="t-cartao space-y-2" data-form-corrigir>
        <label class="block t-legenda text-texto-2">Cliente (o dono do equipamento)
          <select class="input mt-1 w-full" bind:value={correcao.cliente} data-corrigir="cliente">
            {#each v.clientes as c (c.id)}<option value={String(c.id)}>{c.nome}{c.id < 0 ? ' (novo)' : ''}</option>{/each}
          </select></label>
        {#each [['identificacao', 'Identificação'], ['fabricante', 'Fabricante'], ['modelo', 'Modelo'], ['numero_serie', 'Número de série'], ['capacidade', 'Capacidade'], ['observacoes', 'Observações']] as [chave, rotulo] (chave)}
          <label class="block t-legenda text-texto-2">{rotulo}
            <input class="input mt-1 w-full" bind:value={correcao[chave as keyof typeof correcao]} data-corrigir={chave} /></label>
        {/each}
        <button class="btn btn-primario min-h-11 w-full justify-center" disabled={!correcao.identificacao.trim()} onclick={corrigir} data-salvar-correcao>Salvar no celular</button>
      </div>
    {:else if aberto === 'obra'}
      <div class="t-cartao"><FormObra bind:dados={obraCorrigida} onsalvar={corrigirObra} oncancelar={() => (aberto = '')} /></div>
    {/if}

    <div class="t-cartao space-y-2" data-historico>
      <h2 class="font-semibold">Histórico</h2>
      {#each historico as h (`${h.tipo}-${h.codigo}`)}
        <button class="flex w-full items-center justify-between gap-2 text-left" disabled={!h.revisao_id}
          onclick={() => h.revisao_id && abrirDoHistorico(h.revisao_id)} data-item-historico={h.codigo}>
          <span>
            <span class="t-texto">{nomeDoItem(h)}</span>
            <span class="t-legenda text-texto-3">{dataBr(h.data)} · {h.situacao}</span>
          </span>
          {#if h.revisao_id}
            {@const guardado = campo.arquivos.includes(`doc-${h.revisao_id}`)}
            <span class="t-legenda {guardado ? 'text-acento' : 'text-texto-3'}">{guardado ? 'Abrir' : 'Baixar o PDF'}</span>
          {:else}
            <span class="t-legenda text-texto-3">sem PDF</span>
          {/if}
        </button>
      {/each}
      {#if !historico.length}<p class="t-legenda text-texto-3">Nenhuma inspeção no ERP ainda. As enviadas aparecem aqui depois da importação.</p>{/if}
    </div>

    <div class="t-cartao space-y-2" data-arquivos>
      <h2 class="font-semibold">Arquivos</h2>
      {#each doErp as a (a.revisao_id)}
        <button class="flex w-full items-center justify-between gap-2 text-left" onclick={() => abrirGuardado(`rev-${a.revisao_id}`)} data-arquivo={a.revisao_id}>
          <span><span class="t-texto">{a.titulo}</span> <span class="t-legenda text-texto-3">{rotuloTipo(a.tipo)} · {a.nome_arquivo}</span></span>
          <span class="t-legenda {campo.arquivos.includes(`rev-${a.revisao_id}`) ? 'text-acento' : 'text-texto-3'}">{campo.arquivos.includes(`rev-${a.revisao_id}`) ? 'Abrir' : 'na próxima sincronia'}</span>
        </button>
      {/each}
      {#each doCelular as m (m.uuid)}
        {#if m.mudanca.tipo === 'arquivo'}
          <button class="flex w-full items-center justify-between gap-2 text-left" onclick={() => abrirGuardado(m.anexo!)} data-anexo-local>
            <span><span class="t-texto">{m.mudanca.dados.arquivo.titulo}</span> <span class="t-legenda text-texto-3">{m.enviada ? 'esperando o ERP' : 'a enviar'}</span></span>
            <span class="t-legenda text-acento">Abrir</span>
          </button>
        {/if}
      {/each}
      {#if !doErp.length && !doCelular.length}<p class="t-legenda text-texto-3">Nenhum arquivo. A ART de instalação, o livro e o manual anexados no ERP aparecem aqui.</p>{/if}
      {#if aberto === 'anexo'}
        <div class="space-y-2 border-t border-borda pt-2" data-form-anexo>
          <select class="input w-full" bind:value={anexo.tipo} data-anexo-tipo>
            {#each [['art', 'ART'], ['livro', 'Livro do equipamento'], ['manual', 'Manual'], ['foto', 'Foto'], ['outro', 'Outro']] as [valor, rotulo] (valor)}<option value={valor}>{rotulo}</option>{/each}
          </select>
          <input class="input w-full" bind:value={anexo.titulo} placeholder="Título (ART de instalação, manual do fabricante…)" data-anexo-titulo />
          <input class="block w-full t-legenda" type="file" onchange={(x) => (anexo.arquivo = x.currentTarget.files?.[0] ?? null)} data-anexo-arquivo />
          <button class="btn btn-primario min-h-11 w-full justify-center" disabled={!anexo.arquivo} onclick={anexarAgora} data-salvar-anexo>Salvar no celular</button>
        </div>
      {:else}
        <button class="btn min-h-11 w-full justify-center" onclick={() => abrir('anexo')} data-abrir-anexo>Anexar arquivo</button>
      {/if}
    </div>
  </section>
{:else}
  <p class="t-legenda text-texto-3">Equipamento fora da cópia do celular.</p>
{/if}
