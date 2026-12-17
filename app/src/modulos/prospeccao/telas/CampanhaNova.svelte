<script lang="ts">
  import PerfilEmpresas from '../PerfilEmpresas.svelte';
  import { perfilDosFiltros, perfilParaFiltros, perfilVazio, type Perfil } from '../perfil';
  import { filtrosDaBase } from '../filtrosDaBase.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '$lib/api';
  import { ir, rota } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import type { Campanha, Canal, ConfigVendas, ContagemCampanha, Faixa, Filtros, Hipotese, ItemMercado, Segmento, Servico, StatusIa, StatusReceita, TomCampanha } from '$lib/tipos';
  import { CANAIS, PORTES, TONS_CAMPANHA, UFS, data as fmtData, entradas, hojeISO, inteiro, somarDias } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import Icone from '$lib/ui/Icone.svelte';
  import ConfigReceita from '../ConfigReceita.svelte';
  import FormSetor from '../../base/FormSetor.svelte';
  import type { Setor } from '$lib/tipos';
  import { formatarCnae } from '$lib/formato';

  type Item = { codigo: number; nome: string; extra?: string };

  let passo = $state(1);
  let importadas = $state<string[]>([]);
  let servicos = $state<Servico[]>([]);
  let notaPadrao = $state(50);

  // ---- filtros
  let ufs = $state<string[]>([]);
  // setores cadastrados (Campanhas → Setores): é o que define o público
  let todosSetores = $state<Setor[]>([]);
  let setoresIds = $state<number[]>([]);
  let novoSetor = $state(false);
  const setoresEscolhidos = $derived(todosSetores.filter((x) => setoresIds.includes(x.id)));
  async function carregarSetores() {
    try {
      todosSetores = await chamar('setor_listar');
    } catch (e) {
      tratarErro(e);
    }
  }
  let municipios = $state<Item[]>([]);
  // [F25-R02] o perfil das empresas (contato, idade, capital, estabelecimentos, natureza, bairro, CEP)
  let perfil = $state<Perfil>(perfilVazio());
  let faixasCapital = $state<Faixa[]>([]);
  let f = $state({
    portes: [] as string[],
    so_matriz: false,
    excluir_individual: true,
    excluir_clientes: true,
    excluir_outras_campanhas: true,
    bases: [] as string[],
    manter_punidas: false,
    // [F23-R07] só os condomínios edilícios: dispensa o setor
    so_condominios: false,
  });
  // [F10-R05] "Está na base": as bases públicas que cruzam com a Receita pelo CNPJ (importadas em Configurações)
  const BASES_FILTRO: [string, string][] = [
    ['cno', 'Com obra ativa no CNO (construtoras)'],
    ['rntrc', 'Transportadoras de carga (RNTRC)'],
    ['cadastur', 'Hotéis e pousadas (Cadastur)'],
    ['cnes_equip', 'Saúde com ar central, gerador ou oxigênio (CNES)'],
    ['sif', 'Inspeção federal de alimentos (SIF)'],
  ];

  // ---- abordagem
  let a = $state({
    nome: '',
    servico_id: '' as string | number,
    oferta: '',
    gancho: '',
    canais: ['whatsapp', 'email', 'ligacao', 'visita'] as Canal[],
    tom: 'consultivo' as TomCampanha,
    nota_propria: false,
    nota_minima: 50,
  });

  // ---- mensagens (modelos do engenheiro) e IA
  let modelos = $state<Record<string, { assunto: string; texto: string }>>({
    whatsapp: { assunto: '', texto: '' },
    email: { assunto: '', texto: '' },
    ligacao: { assunto: '', texto: '' },
    visita: { assunto: '', texto: '' },
  });
  let campos = $state<{ campo: string; descricao: string }[]>([]);
  let iaInstalada = $state(true);
  let usarIaPesquisa = $state(true);
  // foco desta fase: o Raio-X para o vendedor; mensagens de contato só se pedir
  let usarIaMensagens = $state(false);

  // ---- piloto e segmento
  const modoSegmento = rota.consulta.get('modo') === 'segmento';
  let segmentoId = $state<number | null>(rota.consulta.get('segmento') ? Number(rota.consulta.get('segmento')) : null);
  let segmentoNome = $state('');
  let hipoteses = $state<ItemMercado[]>([]);
  let piloto = $state({
    ativo: rota.consulta.get('piloto') === '1',
    hipotese_id: rota.consulta.get('hipotese') ?? '',
    amostra: 25,
    meta_resposta_pct: 15,
    meta_propostas: 1,
    prazo: somarDias(hojeISO(), 21),
  });
  let salvarSegmento = $state(false);
  let nomeSegmento = $state('');

  let contagem = $state<ContagemCampanha | null>(null);
  let contando = $state(false);
  let erroContagem = $state<string | null>(null);
  let criando = $state(false);

  async function carregarBase() {
    try {
      const s = await chamar('receita_status');
      importadas = s.importadas.map((i) => i.uf);
      if (!ufs.length && importadas.length === 1) ufs = [...importadas];
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(async () => {
    await carregarBase();
    chamar('servico_listar').then((s) => (servicos = s)).catch(() => {});
    chamar('campanha_faixas_capital').then((l) => (faixasCapital = l)).catch(() => {});
    // [F25-R03] "Criar campanha com estes filtros" na lista da base: os filtros vêm prontos
    if (rota.consulta.get('da_base') === '1' && filtrosDaBase.filtros) aplicarFiltrosDaBase(filtrosDaBase.filtros);
    chamar('sistema_preferencias')
      .then((p) => {
        notaPadrao = p.campanhas.nota_minima;
        a.nota_minima = notaPadrao;
        piloto.amostra = p.vendas.amostra_piloto;
        piloto.meta_resposta_pct = p.vendas.meta_resposta_pct;
        piloto.meta_propostas = p.vendas.meta_propostas;
        piloto.prazo = somarDias(hojeISO(), p.vendas.prazo_piloto_dias);
      })
      .catch(() => {});
    chamar('campanha_campos_modelo').then((c) => (campos = c)).catch(() => {});
    chamar('ia_status')
      .then((s) => {
        iaInstalada = s.instalacao.instalado;
        if (!iaInstalada) {
          usarIaPesquisa = false;
          usarIaMensagens = false;
        }
      })
      .catch(() => {});
    chamar('mercado').then((h) => (hipoteses = h)).catch(() => {});
    await carregarSetores();
    if (segmentoId) await carregarSegmento(segmentoId);
    const h = rota.consulta.get('hipotese');
    if (h) await carregarHipotese(Number(h));
  });

  /** Os filtros da lista da base (F25-R03) na campanha nova. */
  function aplicarFiltrosDaBase(fl: Filtros) {
    ufs = [...fl.ufs];
    setoresIds = [...fl.setores];
    f.portes = [...fl.portes];
    perfil = perfilDosFiltros(fl);
    f.so_matriz = fl.so_matriz;
    f.excluir_individual = fl.excluir_individual;
    f.so_condominios = fl.so_condominios;
    f.bases = [...fl.bases];
    if (fl.municipios.length)
      chamar('receita_nomes', { cnaes: [], municipios: fl.municipios })
        .then((n) => (municipios = n.municipios.map((m) => ({ codigo: m.codigo, nome: `${m.nome}/${m.uf ?? ''}` }))))
        .catch(() => {});
    filtrosDaBase.filtros = null;
  }

  async function carregarSegmento(id: number) {
    try {
      const sg = await chamar('segmento_ver', { id });
      segmentoNome = sg.nome;
      nomeSegmento = sg.nome;
      const fl = sg.filtros;
      ufs = [...fl.ufs];
      setoresIds = [...(fl.setores ?? [])];
      const n = await chamar(
        'receita_nomes', { cnaes: [], municipios: fl.municipios });
      municipios = n.municipios.map((m) => ({ codigo: m.codigo, nome: `${m.nome}/${m.uf ?? ''}` }));
      f.portes = [...fl.portes];
      perfil = perfilDosFiltros(fl);
      f.so_matriz = fl.so_matriz;
      f.excluir_individual = fl.excluir_individual;
      f.so_condominios = fl.so_condominios;
      if (!a.nome) a.nome = sg.nome;
    } catch (e) {
      tratarErro(e);
    }
  }

  async function carregarHipotese(id: number) {
    try {
      const h = await chamar('hipotese_ver', { id });
      piloto.hipotese_id = String(h.id);
      a.servico_id = h.servico_id;
      if (!segmentoId) {
        segmentoId = h.segmento_id;
        await carregarSegmento(h.segmento_id);
      }
      a.nome = `${piloto.ativo ? 'Piloto: ' : ''}${h.nome}`.slice(0, 120);
      if (!a.gancho && h.motivos[0]) a.gancho = h.motivos[0].descricao;
    } catch (e) {
      tratarErro(e);
    }
  }

  async function gravarSegmento() {
    if (!nomeSegmento.trim()) return toast.erro('Dê um nome ao segmento');
    try {
      const sg = await chamar('segmento_salvar', {
        id: rota.consulta.get('editar') === '1' ? segmentoId : null,
        dados: { nome: nomeSegmento, filtros: filtros() },
      });
      toast.ok(`Segmento “${sg.nome}” salvo`);
      salvarSegmento = false;
      segmentoId = sg.id;
      if (modoSegmento) ir('/vendas?aba=segmentos');
    } catch (e) {
      tratarErro(e);
    }
  }
  const formGravarSegmento = new Formulario(gravarSegmento);

  function filtros(): Filtros {
    return {
      ufs,
      setores: setoresIds,
      cnaes: [],
      municipios: municipios.map((m) => m.codigo),
      incluir_secundarios: false,
      palavras: null,
      portes: f.portes,
      ...perfilParaFiltros(perfil),
      so_matriz: f.so_matriz,
      excluir_individual: f.excluir_individual,
      excluir_clientes: f.excluir_clientes,
      excluir_outras_campanhas: f.excluir_outras_campanhas,
      bases: f.bases,
      manter_punidas: f.manter_punidas,
      so_condominios: f.so_condominios,
    };
  }

  // [F23-R07] "só condomínios" sozinho já define o público (o setor fica opcional)
  const podeContar = $derived(ufs.length > 0 && (setoresIds.length > 0 || f.so_condominios));
  const faltando = $derived(ufs.filter((u) => !importadas.includes(u)));

  let timer: ReturnType<typeof setTimeout> | undefined;
  let versao = 0;
  $effect(() => {
    // dependências: qualquer filtro
    JSON.stringify(filtros());
    clearTimeout(timer);
    if (!podeContar) {
      contagem = null;
      return;
    }
    timer = setTimeout(contar, 450);
  });

  async function contar() {
    const v = ++versao;
    contando = true;
    erroContagem = null;
    try {
      const r = await chamar('campanha_contar', { filtros: filtros() });
      if (v === versao) contagem = r;
    } catch (e) {
      if (v === versao) {
        erroContagem = (e as Error).message;
        contagem = null;
      }
    } finally {
      if (v === versao) contando = false;
    }
  }

  // ---- buscas (CNAE e município)
  let buscaMun = $state('');
  let opcoesMun = $state<Item[]>([]);
  let tMun: ReturnType<typeof setTimeout> | undefined;

  function procurarMun() {
    clearTimeout(tMun);
    tMun = setTimeout(async () => {
      const ok = ufs.filter((u) => importadas.includes(u));
      if (!ok.length) return (opcoesMun = []);
      try {
        const r = await chamar('receita_municipios', { ufs: ok, texto: buscaMun });
        opcoesMun = r.filter((m) => !municipios.some((x) => x.codigo === m.codigo)).map((m) => ({ codigo: m.codigo, nome: `${m.nome}/${m.uf}`, extra: `${inteiro(m.estabelecimentos)} empresas` }));
      } catch (e) {
        tratarErro(e);
      }
    }, 200);
  }

  function alternarUf(uf: string) {
    ufs = ufs.includes(uf) ? ufs.filter((u) => u !== uf) : [...ufs, uf];
    municipios = municipios.filter((m) => ufs.some((u) => m.nome.endsWith('/' + u)));
  }
  function alternar<T extends string>(lista: T[], v: T) {
    return lista.includes(v) ? lista.filter((x) => x !== v) : [...lista, v];
  }

  function sugerirNome() {
    if (a.nome) return;
    const setor = setoresEscolhidos.map((x) => x.nome).join(' e ');
    const lugar = municipios.length === 1 ? municipios[0].nome.split('/')[0] : ufs.join('/');
    a.nome = `${setor} — ${lugar}`.slice(0, 120);
  }

  function avancar() {
    if (passo === 1) {
      if (!podeContar) return toast.erro('Escolha ao menos um estado e um setor cadastrado (ou só condomínios)');
      if (faltando.length) return toast.erro(`Importe ${faltando.join(', ')} na base da Receita primeiro`);
      if (contagem && contagem.total === 0) return toast.erro('Os filtros não encontraram nenhuma empresa');
      sugerirNome();
    }
    if (passo === 2) {
      if (!a.nome.trim()) return toast.erro('Dê um nome para a campanha');
      if (!a.servico_id) return toast.erro('Escolha o serviço do catálogo que a campanha oferece');
      if (!a.canais.length) return toast.erro('Escolha ao menos um canal');
      if (piloto.ativo && !piloto.hipotese_id) return toast.erro('Piloto testa uma hipótese: escolha qual (ou desmarque o piloto)');
    }
    passo += 1;
  }

  async function criar() {
    criando = true;
    try {
      const c = await chamar('campanha_criar', {
        dados: {
          nome: a.nome,
          filtros: filtros(),
          servico_id: a.servico_id ? Number(a.servico_id) : null,
          oferta: a.oferta || null,
          canais: a.canais,
          tom: a.tom,
          gancho: a.gancho || null,
          nota_minima: a.nota_propria ? Number(a.nota_minima) : null,
          modelos: Object.fromEntries(
            Object.entries(modelos)
              .filter(([k, m]) => a.canais.includes(k as Canal) && m.texto.trim())
              .map(([k, m]) => [k, { assunto: m.assunto || null, texto: m.texto }]),
          ),
          usar_ia_pesquisa: usarIaPesquisa,
          usar_ia_mensagens: usarIaMensagens,
          piloto: piloto.ativo,
          hipotese_id: piloto.hipotese_id ? Number(piloto.hipotese_id) : null,
          segmento_id: segmentoId,
          amostra: piloto.ativo ? Number(piloto.amostra) : null,
          meta_resposta_pct: piloto.ativo ? Number(piloto.meta_resposta_pct) : null,
          meta_propostas: piloto.ativo ? Number(piloto.meta_propostas) : null,
          prazo: piloto.ativo ? piloto.prazo : null,
        },
      });
      toast.ok(`${c.piloto ? 'Piloto' : 'Campanha'} ${c.codigo} criado com ${inteiro(c.numeros.total)} leads`);
      ir(`/campanhas/${c.id}`);
    } catch (e) {
      tratarErro(e);
    } finally {
      criando = false;
    }
  }

  const servicoNome = $derived(servicos.find((s) => s.id === Number(a.servico_id))?.nome);
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4">
    {#if modoSegmento}
      <a class="link t-legenda" href="#/vendas?aba=segmentos">← Segmentos</a>
      <h1 class="titulo-pagina">{rota.consulta.get('editar') === '1' ? `Editar segmento ${segmentoNome}` : 'Novo segmento'}</h1>
      <p class="sub">Um segmento é um filtro salvo da base da Receita (ex.: padarias de BH). Ele mede o tamanho do mercado e vira campanha com um clique.</p>
    {:else}
      <a class="link t-legenda" href="#/campanhas">← Campanhas</a>
      <h1 class="titulo-pagina">{piloto.ativo ? 'Novo piloto' : 'Nova campanha'}</h1>
      {#if segmentoNome}<p class="sub">Filtros do segmento “{segmentoNome}”.</p>{/if}
    {/if}
  </div>

  {#if !modoSegmento}
  <ol class="mb-4 flex gap-2 t-texto">
    {#each ['Quem procurar', 'Como abordar', 'Revisar e criar'] as t, i (t)}
      <li class="flex items-center gap-2 rounded-full border px-3 py-1 {passo === i + 1 ? 'border-acento bg-acento-suave font-medium text-acento' : passo > i + 1 ? 'border-ok/30 text-ok' : 'border-borda text-texto-3'}">
        <span class="tabular-nums">{passo > i + 1 ? '✓' : i + 1}</span>{t}
      </li>
    {/each}
  </ol>
  {/if}

  <div class="grid gap-4 lg:grid-cols-[1fr_320px]">
    <div class="min-w-0">
      {#if passo === 1}
        <section class="card mb-4 p-4">
          <div class="rotulo">Estados <span class="font-normal text-texto-3">(pode escolher vários)</span></div>
          <div class="flex flex-wrap gap-1">
            {#each UFS as uf (uf)}
              <button type="button" onclick={() => alternarUf(uf)} title={importadas.includes(uf) ? 'Na base local' : 'Ainda não importado'}
                class="w-10 rounded border py-1 t-legenda font-medium transition-colors {ufs.includes(uf) ? 'border-acento bg-acento text-sobre-cor' : importadas.includes(uf) ? 'border-ok/40 text-ok hover:border-acento/40' : 'border-borda text-texto-3 hover:border-acento/40'}">{uf}</button>
            {/each}
          </div>
          <p class="mt-1 t-legenda text-texto-3">Em verde, os estados que já estão na base local.</p>
          {#if faltando.length}
            <div class="mt-3 rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 t-texto text-alerta">
              {faltando.join(', ')} ainda não {faltando.length > 1 ? 'estão' : 'está'} na base local. Importe abaixo — o Eng mostra o tamanho antes de baixar.
            </div>
            <div class="mt-3"><ConfigReceita compacto onimportado={async () => { await carregarBase(); contar(); }} /></div>
          {/if}
        </section>

        <section class="card mb-4 p-4">
          <div class="flex items-center gap-2">
            <div class="rotulo">Setores <span class="font-normal text-texto-3">(cadastrados em Setores e listas — atividades oficiais + palavras no nome)</span></div>
            <button type="button" class="btn btn-sm ml-auto" onclick={() => (novoSetor = true)}>+ Novo setor</button>
          </div>
          {#if !todosSetores.length}
            <p class="t-texto text-texto-2">Nenhum setor cadastrado ainda. Cadastre o primeiro: nome (ex.: “Construtoras”) e as atividades da tabela oficial de CNAE.</p>
          {:else}
            <div class="grid gap-1.5 sm:grid-cols-2">
              {#each todosSetores as st (st.id)}
                <label class="flex items-start gap-2 rounded-[2px] border px-3 py-2 t-texto {setoresIds.includes(st.id) ? 'border-acento bg-acento-suave' : 'border-borda hover:border-acento/40'}">
                  <input type="checkbox" class="mt-0.5" checked={setoresIds.includes(st.id)} onchange={() => (setoresIds = setoresIds.includes(st.id) ? setoresIds.filter((x) => x !== st.id) : [...setoresIds, st.id])} />
                  <span><b>{st.nome}</b>
                    <span class="block t-legenda text-texto-3">{st.cnaes.map((c) => formatarCnae(c.codigo)).join(', ')}{st.palavras ? ` · nome: ${st.palavras}` : ''}</span></span>
                </label>
              {/each}
            </div>
          {/if}
        </section>

        <section class="card mb-4 p-4">
          <div class="rotulo">Cidades (opcional — vazio = todo o estado)</div>
          <div class="relative">
            <input class="input" placeholder={ufs.some((u) => importadas.includes(u)) ? 'Digite o nome da cidade…' : 'Escolha um estado importado primeiro'}
              bind:value={buscaMun} oninput={procurarMun} onfocus={procurarMun} disabled={!ufs.some((u) => importadas.includes(u))} />
            {#if opcoesMun.length}
              <div class="absolute z-10 mt-1 max-h-64 w-full overflow-y-auto rounded-[2px] border border-borda bg-superficie shadow-lg">
                {#each opcoesMun as o (o.codigo)}
                  <button type="button" class="flex w-full justify-between gap-2 px-3 py-1.5 text-left t-texto hover:bg-superficie-2"
                    onclick={() => { municipios = [...municipios, o]; opcoesMun = []; buscaMun = ''; }}>
                    <span>{o.nome}</span><span class="t-legenda text-texto-3">{o.extra}</span>
                  </button>
                {/each}
              </div>
            {/if}
          </div>
          {#if municipios.length}
            <div class="mt-2 flex flex-wrap gap-1.5">
              {#each municipios as m (m.codigo)}
                <span class="inline-flex items-center gap-1 rounded-full border border-acento/30 bg-acento-suave px-2 py-0.5 t-legenda">{m.nome}
                  <button type="button" aria-label="Remover" onclick={() => (municipios = municipios.filter((x) => x.codigo !== m.codigo))}><Icone nome="x" tamanho={12} /></button>
                </span>
              {/each}
            </div>
          {/if}
        </section>

        <section class="card mb-4 p-4">
          <div class="rotulo">Perfil das empresas</div>
          <div class="mb-3 flex flex-wrap gap-3 t-texto">
            {#each Object.entries(PORTES) as [k, v] (k)}
              <label class="flex items-center gap-1.5"><input type="checkbox" checked={f.portes.includes(k)} onchange={() => (f.portes = alternar(f.portes, k))} />{v}</label>
            {/each}
            <span class="t-legenda text-texto-3">(nenhum marcado = todos)</span>
          </div>
          <PerfilEmpresas bind:perfil faixas={faixasCapital} />
          <div class="mt-2 grid gap-1.5 t-texto sm:grid-cols-2">
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={f.excluir_individual} /> Tirar MEI/empresário individual</label>
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={f.so_matriz} /> Só matrizes (sem filiais)</label>
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={f.excluir_clientes} /> Tirar quem já está nas minhas empresas</label>
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={f.excluir_outras_campanhas} /> Tirar quem já está em outra campanha</label>
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={f.manter_punidas} /> Manter as empresas punidas (CEIS e CNEP)</label>
            <label class="flex items-center gap-2" title="Natureza jurídica 308-5 na Receita: PMOC, linha de vida na cobertura e elevador"><input type="checkbox" bind:checked={f.so_condominios} data-so-condominios /> Só condomínios edilícios (dispensa o setor)</label>
          </div>
          <div class="mt-3" data-filtro-bases>
            <div class="rotulo">Está na base <span class="font-normal text-texto-3">(qualquer uma das marcadas; vazio = todas as empresas)</span></div>
            <div class="mt-1 grid gap-1.5 t-texto sm:grid-cols-2">
              {#each BASES_FILTRO as [k, v] (k)}
                <label class="flex items-center gap-2"><input type="checkbox" checked={f.bases.includes(k)}
                  onchange={() => (f.bases = f.bases.includes(k) ? f.bases.filter((b) => b !== k) : [...f.bases, k])} /> {v}</label>
              {/each}
            </div>
          </div>
        </section>
      {:else if passo === 2}
        <section class="card mb-4 p-4">
          <div class="grade-form">
            <Campo rotulo="Nome da campanha" obrigatorio classe="inteiro"><input class="input" bind:value={a.nome} /></Campo>
            <Campo rotulo="Serviço do catálogo" obrigatorio dica="Não achou? Cadastre em Catálogo de serviços">
              <select class="input" bind:value={a.servico_id}>
                <option value="">— escolha o serviço —</option>
                {#each servicos as s (s.id)}<option value={s.id}>{s.nome}</option>{/each}
              </select>
            </Campo>
            <div></div>
            <Campo rotulo="O que vai oferecer" dica="A IA usa isto para avaliar a aderência e escrever as mensagens" classe="inteiro">
              <textarea class="input" rows="2" bind:value={a.oferta} placeholder="Ex.: laudo de NR-12 para máquinas e adequação, com ART, em até 15 dias"></textarea>
            </Campo>
            <Campo rotulo="Argumento / gancho (opcional)" dica="Por que agora? Ex.: fiscalização, prazo legal, sazonalidade" classe="inteiro">
              <textarea class="input" rows="2" bind:value={a.gancho} placeholder="Ex.: o Ministério do Trabalho intensificou a fiscalização de NR-12 em 2026"></textarea>
            </Campo>
          </div>
        </section>
        <section class="card mb-4 p-4">
          <div class="rotulo">Mensagens para</div>
          <div class="mb-3 flex flex-wrap gap-2">
            {#each entradas(CANAIS) as [k, v] (k)}
              <button type="button" onclick={() => (a.canais = alternar(a.canais, k))}
                class="flex items-center gap-1.5 rounded-[2px] border px-3 py-1.5 t-texto {a.canais.includes(k) ? 'border-acento bg-acento-suave text-acento' : 'border-borda text-texto-2'}">
                <Icone nome={k === 'ligacao' ? 'telefone' : k} tamanho={14} />{v}
              </button>
            {/each}
          </div>
          <div class="rotulo">Tom</div>
          <div class="mb-3 flex flex-wrap gap-2">
            {#each entradas(TONS_CAMPANHA) as [k, v] (k)}
              <label class="flex items-center gap-1.5 t-texto"><input type="radio" name="tom" value={k} bind:group={a.tom} />{v}</label>
            {/each}
          </div>
          <label class="flex items-center gap-2 t-texto"><input type="checkbox" bind:checked={a.nota_propria} /> Nota mínima própria para esta campanha (padrão: {notaPadrao})</label>
          {#if a.nota_propria}
            <div class="mt-2 flex items-center gap-3"><input type="range" min="0" max="100" step="5" class="w-64" bind:value={a.nota_minima} /><b>{a.nota_minima}</b></div>
          {/if}
        </section>

        <section class="card mb-4 p-4">
          <div class="rotulo">Modelos de mensagem <span class="font-normal text-texto-3">(seu texto; a IA, se ligada, personaliza a partir dele)</span></div>
          <p class="mb-2 t-legenda text-texto-3">
            Campos: {#each campos as c, i (c.campo)}<code class="rounded bg-superficie-2 px-1" title={c.descricao}>{c.campo}</code>{i < campos.length - 1 ? ' ' : ''}{/each}
          </p>
          <div class="flex flex-col gap-3">
            {#each a.canais as k (k)}
              <div>
                <div class="mb-1 flex items-center gap-1.5 t-legenda font-medium"><Icone nome={k === 'ligacao' ? 'telefone' : k} tamanho={13} />{CANAIS[k]}{k === 'ligacao' ? ' (roteiro)' : k === 'visita' ? ' (roteiro da visita)' : ''}</div>
                {#if k === 'email'}<input class="input mb-1" bind:value={modelos[k].assunto} placeholder="Assunto do e-mail" />{/if}
                <textarea class="input" rows="3" bind:value={modelos[k].texto}
                  placeholder={k === 'whatsapp' ? 'Olá {primeiro_nome}, aqui é {remetente}, da {escritorio}. Vi que a {empresa} …' : 'Deixe vazio para a IA escrever (ou para escrever na tela do lead)'}></textarea>
              </div>
            {/each}
          </div>
          <div class="mt-3 grid gap-1.5 t-texto sm:grid-cols-2">
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={usarIaPesquisa} disabled={!iaInstalada} /> IA escreve o Raio-X de cada empresa e dá a nota</label>
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={usarIaMensagens} disabled={!iaInstalada} /> IA também escreve mensagens de primeiro contato (opcional)</label>
          </div>
          <p class="mt-1 t-legenda text-texto-3">
            {#if !iaInstalada}A IA não está instalada: a nota vem dos dados da Receita e as mensagens dos seus modelos. Nada fica parado.
            {:else}Sem IA, a nota vem dos dados da Receita e as mensagens saem dos seus modelos; canal sem modelo você escreve na tela do lead.{/if}
          </p>
        </section>

        <section class="card mb-4 p-4">
          <label class="flex items-center gap-2 t-texto font-medium"><input type="checkbox" bind:checked={piloto.ativo} /> Rodar como piloto (testar uma hipótese numa amostra pequena antes de escalar)</label>
          {#if piloto.ativo}
            <div class="mt-3 grade-form">
              <Campo rotulo="Hipótese" obrigatorio classe="inteiro">
                <select class="input" bind:value={piloto.hipotese_id} onchange={() => piloto.hipotese_id && carregarHipotese(Number(piloto.hipotese_id))}>
                  <option value="">Escolha…</option>
                  {#each hipoteses as h (h.id)}<option value={String(h.id)}>{h.codigo} · {h.nome}</option>{/each}
                </select>
              </Campo>
              <Campo rotulo="Amostra (empresas sorteadas)" dica="Só empresas com telefone ou e-mail"><input class="input" type="number" min="5" max="500" bind:value={piloto.amostra} /></Campo>
              <Campo rotulo="Prazo para decidir"><input class="input" type="date" bind:value={piloto.prazo} /></Campo>
              <Campo rotulo="Meta de resposta (%)"><input class="input" type="number" min="1" max="100" bind:value={piloto.meta_resposta_pct} /></Campo>
              <Campo rotulo="Meta de propostas"><input class="input" type="number" min="0" bind:value={piloto.meta_propostas} /></Campo>
            </div>
            {#if !hipoteses.length}<p class="mt-2 t-legenda text-alerta">Nenhuma hipótese cadastrada. Crie em <a class="link" href="#/vendas?aba=mercado">Resultados → Mercado</a>.</p>{/if}
          {/if}
        </section>
      {:else}
        <section class="card mb-4 p-4 t-texto">
          <h2 class="mb-2 t-cartao font-semibold">{a.nome}</h2>
          <dl class="grid gap-x-4 gap-y-1.5 sm:grid-cols-[160px_1fr]">
            <dt class="text-texto-2">Estados</dt><dd>{ufs.join(', ')}</dd>
            <dt class="text-texto-2">Cidades</dt><dd>{municipios.length ? municipios.map((m) => m.nome).join(', ') : 'todas'}</dd>
            <dt class="text-texto-2">Setores</dt><dd>{setoresEscolhidos.map((x) => x.nome).join('; ') || '—'}</dd>
            <dt class="text-texto-2">Oferta</dt><dd>{[servicoNome, a.oferta].filter(Boolean).join(' — ')}</dd>
            {#if a.gancho}<dt class="text-texto-2">Gancho</dt><dd>{a.gancho}</dd>{/if}
            <dt class="text-texto-2">Canais</dt><dd>{a.canais.map((k) => CANAIS[k]).join(', ')} · tom {TONS_CAMPANHA[a.tom].toLowerCase()}</dd>
            <dt class="text-texto-2">Mensagens a partir de</dt><dd>nota {a.nota_propria ? a.nota_minima : notaPadrao}</dd>
            <dt class="text-texto-2">Modelos</dt><dd>{a.canais.filter((k) => modelos[k]?.texto.trim()).map((k) => CANAIS[k]).join(', ') || 'nenhum'}</dd>
            <dt class="text-texto-2">IA</dt><dd>{usarIaPesquisa ? 'pesquisa' : 'sem pesquisa'} · {usarIaMensagens ? 'mensagens' : 'sem mensagens'}</dd>
            {#if piloto.ativo}
              <dt class="text-texto-2">Piloto</dt>
              <dd>amostra de {piloto.amostra} · meta {piloto.meta_resposta_pct}% de resposta e {piloto.meta_propostas} proposta(s) · decidir até {fmtData(piloto.prazo)}</dd>
            {/if}
          </dl>
          <p class="mt-3 rounded-[2px] bg-superficie-2 px-3 py-2 text-texto-2">
            Ao criar, os leads entram na fila em ordem de chance (contato, porte, idade e capital pela Receita). Com o Eng aberto, a fila pesquisa cada empresa na internet, a IA local avalia a aderência e escreve as mensagens. Nada é enviado sozinho: você revisa, aprova e dispara.
          </p>
        </section>
      {/if}

      <div class="flex justify-between">
        {#if modoSegmento}
          <button class="btn" onclick={() => ir('/vendas?aba=segmentos')}>Cancelar</button>
          <button class="btn btn-primario" disabled={!podeContar} onclick={() => (salvarSegmento = true)}>Salvar segmento</button>
        {:else}
        <span class="flex gap-2">
          <button class="btn" onclick={() => (passo > 1 ? (passo -= 1) : ir('/campanhas'))}>{passo > 1 ? 'Voltar' : 'Cancelar'}</button>
          {#if passo === 1 && podeContar}<button class="btn btn-fantasma" onclick={() => (salvarSegmento = true)}>Salvar filtros como segmento</button>{/if}
        </span>
        {#if passo < 3}
          <button class="btn btn-primario" onclick={avancar}>Continuar</button>
        {:else}
          <button class="btn btn-primario" disabled={criando} onclick={criar}>{criando ? 'Criando…' : piloto.ativo ? `Criar piloto com ${Math.min(piloto.amostra, contagem?.total ?? 0)} empresas sorteadas` : `Criar campanha com ${inteiro(contagem?.total ?? 0)} leads`}</button>
        {/if}
        {/if}
      </div>
    </div>

    <aside class="lg:sticky lg:top-4 lg:self-start">
      <div class="card p-4">
        <div class="rotulo">Empresas encontradas</div>
        {#if !podeContar}
          <p class="t-texto text-texto-3">Escolha estados e um setor para ver quantas empresas a campanha terá.</p>
        {:else if erroContagem}
          <p class="t-texto text-perigo">{erroContagem}</p>
        {:else if contagem}
          <div class="t-pagina font-semibold tabular-nums {contando ? 'opacity-50' : ''}">{inteiro(contagem.total)}</div>
          <div class="mt-1 space-y-0.5 t-legenda text-texto-2">
            <div>{inteiro(contagem.com_telefone)} com telefone · {inteiro(contagem.com_celular)} com celular</div>
            <div>{inteiro(contagem.com_email)} com e-mail</div>
          </div>
          {#if contagem.ufs_faltando.length}<p class="mt-2 t-legenda text-alerta">Sem dados de {contagem.ufs_faltando.join(', ')} ainda.</p>{/if}
          {#if contagem.amostra.length}
            <div class="mt-3 border-t border-borda pt-2">
              <div class="mb-1 t-legenda font-medium text-texto-3 uppercase">Primeiros da fila</div>
              {#each contagem.amostra as e (e.cnpj)}
                <div class="flex justify-between gap-2 py-0.5 t-legenda"><span class="truncate">{e.nome}</span><span class="shrink-0 text-texto-3">{e.cidade ?? e.uf}</span></div>
              {/each}
            </div>
          {/if}
        {:else}
          <p class="t-texto text-texto-3">{contando ? 'Contando…' : ''}</p>
        {/if}
      </div>
    </aside>
  </div>
</div>

<FormModal bind:aberto={salvarSegmento} titulo="Salvar segmento" largura="max-w-md" form={formGravarSegmento} classe="">
  <Campo rotulo="Nome do segmento" obrigatorio dica="Ex.: Padarias de BH, Construtoras médias de MG">
    <input class="input" bind:value={nomeSegmento} />
  </Campo>
  {#if contagem}<p class="mt-2 t-legenda text-texto-2">{inteiro(contagem.total)} empresas hoje com estes filtros.</p>{/if}
</FormModal>

<FormSetor bind:aberto={novoSetor} onsalvo={async (st) => { await carregarSetores(); setoresIds = [...setoresIds, st.id]; }} />
