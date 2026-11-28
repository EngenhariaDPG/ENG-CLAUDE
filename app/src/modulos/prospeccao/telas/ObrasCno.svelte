<script lang="ts">
  // Obras do CNO (fase 9, F9-R03 e F9-R04): as obras das cidades escolhidas no Cadastro Nacional de Obras da
  // Receita, com a construtora e o contato dela (da base da Receita, quando o CNPJ está lá). A atualização baixa
  // o arquivo aberto (300 MB) em segundo plano, com o progresso e "Parar". "Tenho interesse" vira oportunidade
  // com origem "Obra nova (CNO)"; "Descartar" guarda o motivo; "Reabrir" volta a descartada para as novas.
  // No molde de lista, como as Licitações; as abas pedem ao banco só a marcação escolhida.
  import { onDestroy, onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import { cnpj, data, inteiro, moeda, paraDecimal, relativo, telefone } from '$lib/formato';
  import type { ConfigObrasCno, ObraNaLista, PainelObrasCno, Progresso, Servico, SituacaoCno } from '$lib/tipos';
  import Badge from '$lib/ui/Badge.svelte';
  import BarraProgresso from '$lib/ui/BarraProgresso.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  /** As situações do CNO, na ordem em que aparecem nas escolhas. */
  const SITUACOES: Record<SituacaoCno, string> = { ativa: 'Ativa', paralisada: 'Paralisada', suspensa: 'Suspensa', encerrada: 'Encerrada', nula: 'Nula', outra: 'Outra' };
  const TOM_SITUACAO: Record<string, 'verde' | 'amarelo' | 'cinza' | 'vermelho'> = { ativa: 'verde', paralisada: 'amarelo', suspensa: 'amarelo', encerrada: 'cinza', nula: 'vermelho', outra: 'cinza' };
  /** A qualificação do responsável (códigos da Receita, os mesmos do crate eng-cno). */
  const QUALIFICACOES: Record<string, string> = { '70': 'Proprietário do imóvel', '57': 'Dono da obra', '64': 'Incorporador', '53': 'Construtora', '111': 'Sociedade líder de consórcio', '109': 'Consórcio', '110': 'Construção em nome coletivo' };
  const qualificacao = (q: string | null | undefined) => QUALIFICACOES[(q ?? '').replace(/^0+/, '')] ?? 'Responsável';
  /** A unidade da área como se escreve ("M2" no arquivo da Receita → m²). */
  const unidade = (u: string | null | undefined) => (!u || /^m2$/i.test(u) ? 'm²' : u.toLowerCase());
  /** 900000000001 → 90.000.00000/01 */
  const numeroCno = (c: string) => (c.length === 12 ? `${c.slice(0, 2)}.${c.slice(2, 5)}.${c.slice(5, 10)}/${c.slice(10)}` : c);

  let p = $state<PainelObrasCno | null>(null);
  let aba = $state('nova');
  let texto = $state('');
  let andamento = $state<Progresso | null>(null);
  let timer: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(timer));

  async function carregar() {
    try {
      p = await chamar('obra_cno_painel', { filtro: { marcacao: aba || null, texto: texto || null } });
      andamento = p.progresso;
    } catch (e) {
      tratarErro(e);
    }
  }
  /** Pergunta o andamento enquanto a atualização roda; no fim avisa e recarrega a lista. */
  async function acompanhar(avisar = false) {
    clearTimeout(timer);
    try {
      andamento = await chamar('obra_cno_estado', {});
      if (andamento.ativo) timer = setTimeout(() => acompanhar(true), 1500);
      else if (avisar) {
        if (andamento.erro) toast.erro(andamento.erro);
        else if (andamento.resultado) toast.ok(andamento.resultado);
        carregar();
      }
    } catch {
      /* sem banco */
    }
  }
  onMount(() => acompanhar());
  // a aba trocada pede a lista de novo (e a primeira carga)
  $effect(() => {
    void aba;
    carregar();
  });
  async function atualizar() {
    if (!p?.config.cidades.length) return editarConfig();
    if (await executar('obra_cno_atualizar', {})) acompanhar(true);
  }
  async function parar() {
    andamento = await chamar('obra_cno_parar', {});
    acompanhar(true);
  }

  const abas = $derived([
    { id: 'nova', rotulo: 'Novas', contagem: p?.novas ?? 0 },
    { id: 'interesse', rotulo: 'Com interesse', contagem: p?.interesse ?? 0 },
    { id: 'descartada', rotulo: 'Descartadas', contagem: p?.descartadas ?? 0 },
  ]);

  // ---- as escolhas: uma cidade por linha ("Juiz de Fora/MG"), as situações e os meses
  let abrirConfig = $state(false);
  let cfg = $state({ cidades: '', situacoes: [] as SituacaoCno[], meses: 24 });
  function editarConfig() {
    if (!p) return;
    cfg = { cidades: p.config.cidades.map((c) => `${c.nome}/${c.uf}`).join('\n'), situacoes: [...p.config.situacoes], meses: Number(p.config.meses) };
    abrirConfig = true;
  }
  /** "Juiz de Fora/MG", "Juiz de Fora - MG" ou "MG Juiz de Fora" → { uf, nome }. */
  function cidade(linha: string) {
    const t = linha.trim();
    const fim = t.match(/^(.+?)\s*[/\-–,]\s*([A-Za-z]{2})$/);
    if (fim) return { nome: fim[1].trim(), uf: fim[2].toUpperCase() };
    const comeco = t.match(/^([A-Za-z]{2})\s+(.+)$/);
    return comeco ? { uf: comeco[1].toUpperCase(), nome: comeco[2].trim() } : { uf: '', nome: t };
  }
  const formConfig = new Formulario(async () => {
    const c: ConfigObrasCno = { cidades: cfg.cidades.split('\n').filter((l) => l.trim()).map(cidade), situacoes: cfg.situacoes, meses: Number(cfg.meses) };
    await chamar('obra_cno_config_salvar', { config: c });
    toast.ok('Escolhas gravadas');
    abrirConfig = false;
    carregar();
  });

  // ---- tenho interesse
  let servicos = $state<Servico[]>([]);
  let alvo = $state<ObraNaLista | null>(null);
  let abrirInteresse = $state(false);
  let di = $state({ servico_id: '', valor: '' });
  function interesse(o: ObraNaLista) {
    alvo = o;
    di = { servico_id: '', valor: '' };
    abrirInteresse = true;
    chamar('servico_listar').then((s) => (servicos = s)).catch(() => {});
  }
  const formInteresse = new Formulario(async () => {
    if (!alvo) return;
    const op = await chamar('obra_cno_interesse', { cno: alvo.cno, dados: { servico_id: di.servico_id ? Number(di.servico_id) : null, valor_estimado: paraDecimal(di.valor) } });
    toast.ok(`Oportunidade ${op.codigo} criada`);
    abrirInteresse = false;
    ir(`/oportunidades/${op.id}`);
  });

  // ---- descartar, com o motivo
  let abrirDescarte = $state(false);
  let motivo = $state('');
  function descartar(o: ObraNaLista) {
    alvo = o;
    motivo = '';
    abrirDescarte = true;
  }
  const formDescarte = new Formulario(async () => {
    if (!alvo) return;
    await chamar('obra_cno_descartar', { cnos: [alvo.cno], motivo: motivo || null });
    toast.ok('Obra descartada');
    abrirDescarte = false;
    carregar();
  });
  async function reabrir(o: ObraNaLista) {
    // o comando devolve null quando dá certo: recarrega sempre (no erro, a lista fica como estava)
    await executar('obra_cno_reabrir', { cno: o.cno }, 'Obra de volta às novas');
    carregar();
  }
</script>

<MoldeLista titulo="Obras do CNO" semFicha
  explicacao="Obras das cidades escolhidas no Cadastro Nacional de Obras da Receita, com a construtora. “Tenho interesse” cria a oportunidade com origem Obra nova (CNO)."
  bind:busca={texto} dicaBusca="Buscar obra, construtora ou CNO" onbuscar={carregar} {abas} bind:aba>
  {#snippet numeros()}
    {#if p}
      <p class="t-legenda text-texto-3">
        {p.config.cidades.length ? p.config.cidades.map((c) => `${c.nome}/${c.uf}`).join(', ') : 'nenhuma cidade escolhida'} ·
        {p.config.situacoes.map((s) => SITUACOES[s]).join(', ')} · {p.config.meses ? `início nos últimos ${p.config.meses} meses` : 'qualquer início'} ·
        {p.atualizado_em ? `última atualização ${relativo(p.atualizado_em)}` : 'ainda não atualizou'}
      </p>
    {/if}
    {#if andamento?.ativo}<div class="mt-2"><BarraProgresso p={andamento} /></div>{/if}
  {/snippet}
  {#snippet outras()}<button class="btn" onclick={editarConfig}>O que guardar</button>{/snippet}
  {#snippet acao()}
    {#if andamento?.ativo}
      <button class="btn" onclick={parar}>Parar</button>
    {:else}
      <button class="btn btn-primario" onclick={atualizar}>Atualizar agora</button>
    {/if}
  {/snippet}
  {#snippet resumo()}{inteiro(p?.obras.length ?? 0)} obra(s){/snippet}
  {#if !p}
    <Carregando />
  {:else if !p.obras.length}
    <Vazio titulo="Nenhuma obra aqui"
      texto={!p.config.cidades.length ? 'Escolha as cidades em "O que guardar" e clique em "Atualizar agora".' : p.atualizado_em ? 'Nenhuma obra nesta aba.' : 'Clique em "Atualizar agora": o arquivo da Receita tem 300 MB e leva alguns minutos.'} />
  {:else}
    <div class="overflow-x-auto">
      <table class="tabela">
        <thead><tr><th>Início</th><th>Obra</th><th>Responsável</th><th class="num">Área</th><th></th></tr></thead>
        <tbody>
          {#each p.obras as o (o.cno)}
            <tr data-cno={o.cno}>
              <td class="whitespace-nowrap t-legenda">{o.inicio ? data(o.inicio) : '—'}<div class="text-texto-3">{o.inicio ? relativo(o.inicio) : ''}</div></td>
              <td class="t-legenda">
                <div class="font-medium">{o.nome || 'Obra sem nome'}</div>
                <div class="text-texto-3">{o.endereco ?? ''}{o.municipio ? ` · ${o.municipio}/${o.uf ?? ''}` : ''}</div>
                <div class="mt-0.5 flex flex-wrap items-center gap-1">
                  <Badge texto={SITUACOES[o.situacao as SituacaoCno] ?? o.situacao} tom={TOM_SITUACAO[o.situacao] ?? 'cinza'} />
                  <span class="text-texto-3">CNO {numeroCno(o.cno)}</span>
                  {#if o.fora_do_arquivo}<Badge texto="Saiu do arquivo da Receita" tom="cinza" />{/if}
                </div>
                {#if o.oportunidade_id}<a class="link" href="#/oportunidades/{o.oportunidade_id}">Ver a oportunidade</a>{/if}
                {#if o.marcacao === 'descartada' && o.motivo}<div class="text-texto-3">{o.motivo}</div>{/if}
              </td>
              <td class="t-legenda">
                {#if o.cnpj_responsavel}
                  <div class="font-medium">{o.nome_empresarial ?? cnpj(o.cnpj_responsavel)}</div>
                  <div class="text-texto-3">{qualificacao(o.qualificacao)} · {cnpj(o.cnpj_responsavel)}</div>
                  {#if o.telefone1 || o.telefone2}<div>{[o.telefone1, o.telefone2].filter(Boolean).map((t) => telefone(t)).join(' · ')}</div>{/if}
                  {#if o.email}<div>{o.email}</div>{/if}
                  {#if o.empresa_id}<a class="link" href="#/empresas/{o.empresa_id}">Já está nas empresas</a>{/if}
                {:else}
                  <div class="text-texto-3">Pessoa física (o CNO não traz o CPF)</div>
                {/if}
              </td>
              <td class="num t-legenda whitespace-nowrap">{o.area ? `${inteiro(Math.round(o.area))} ${unidade(o.unidade)}` : '—'}</td>
              <td><div class="flex flex-col items-end gap-1">
                {#if o.marcacao === 'nova'}
                  {#if o.cnpj_responsavel}<button class="btn btn-sm" onclick={() => interesse(o)}>Tenho interesse</button>{/if}
                  <button class="btn btn-sm btn-fantasma" onclick={() => descartar(o)}>Descartar</button>
                {:else if o.marcacao === 'descartada'}
                  <button class="btn btn-sm" onclick={() => reabrir(o)}>Reabrir</button>
                {/if}
              </div></td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</MoldeLista>

<FormModal bind:aberto={abrirConfig} titulo="O que guardar do CNO" form={formConfig} rotulo="Salvar">
  <Campo rotulo="Cidades (uma por linha)" classe="inteiro" dica="ex.: Juiz de Fora/MG; até 30 cidades, sem diferença de acento e maiúsculas" erro={formConfig.de('cidades', 'Escreva a cidade e a UF, como Juiz de Fora/MG')}>
    <textarea class="input t-legenda" rows="6" bind:value={cfg.cidades}></textarea>
  </Campo>
  <div class="inteiro">
    <div class="rotulo">Situações</div>
    <div class="flex flex-wrap gap-3 t-texto">
      {#each Object.entries(SITUACOES) as [k, v] (k)}
        {@const s = k as SituacaoCno}
        <label class="flex items-center gap-1.5"><input type="checkbox" checked={cfg.situacoes.includes(s)} onchange={() => (cfg.situacoes = cfg.situacoes.includes(s) ? cfg.situacoes.filter((x) => x !== s) : [...cfg.situacoes, s])} />{v}</label>
      {/each}
    </div>
    {#if formConfig.de('situacoes', 'x')}<p class="t-legenda text-perigo">Escolha ao menos uma situação</p>{/if}
  </div>
  <Campo rotulo="Início nos últimos (meses)" dica="0: qualquer início"><input class="input w-24" type="number" min="0" max="240" bind:value={cfg.meses} /></Campo>
</FormModal>

<FormModal bind:aberto={abrirInteresse} titulo="Tenho interesse na obra" form={formInteresse} rotulo="Criar oportunidade">
  {#if alvo}
    <p class="inteiro t-legenda text-texto-2">{alvo.nome || numeroCno(alvo.cno)} — {alvo.nome_empresarial ?? ''}. A empresa é achada pelo CNPJ ou cadastrada agora.</p>
    <Campo rotulo="Serviço do catálogo" obrigatorio erro={formInteresse.de('servico_id', 'Escolha o serviço')}>
      <select class="input" bind:value={di.servico_id}><option value="">Escolha…</option>{#each servicos as s (s.id)}<option value={String(s.id)}>{s.nome}</option>{/each}</select>
    </Campo>
    <Campo rotulo="Valor estimado" dica={alvo.area ? `obra de ${inteiro(Math.round(alvo.area))} ${unidade(alvo.unidade)}; opcional` : 'opcional'}><input class="input" bind:value={di.valor} placeholder={moeda(0)} /></Campo>
  {/if}
</FormModal>

<FormModal bind:aberto={abrirDescarte} titulo="Descartar a obra" form={formDescarte} rotulo="Descartar">
  {#if alvo}<p class="inteiro t-legenda text-texto-2">{alvo.nome || numeroCno(alvo.cno)}</p>{/if}
  <Campo rotulo="Motivo" classe="inteiro" dica="opcional; fica na aba Descartadas"><input class="input" bind:value={motivo} maxlength="200" /></Campo>
</FormModal>
