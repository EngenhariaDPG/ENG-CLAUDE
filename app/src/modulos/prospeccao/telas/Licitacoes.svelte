<script lang="ts">
  // Editais abertos (ADR 0033): licitações com proposta aberta no PNCP cujo objeto fala dos seus
  // serviços. Busca em segundo plano; interesse vira oportunidade (origem licitação). No molde de
  // lista desde a 2.45 [F6-R02]: as situações viraram abas com a contagem.
  import { onDestroy, onMount } from 'svelte';
  import { abrirLink, chamar, executar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import { dataHora, inteiro, moeda, paraDecimal, relativo } from '$lib/formato';
  import type { ConfigEditais, Edital, PainelEditais, Progresso, Servico } from '$lib/tipos';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  const MODALIDADES: Record<number, string> = { 6: 'Pregão eletrônico', 8: 'Dispensa', 4: 'Concorrência eletrônica', 7: 'Pregão presencial', 5: 'Concorrência presencial', 9: 'Inexigibilidade' };

  let p = $state<PainelEditais | null>(null);
  // os descartados vêm à parte (o painel sem situação traz os novos e os com interesse)
  let descartados = $state<Edital[]>([]);
  let situacao = $state('');
  let texto = $state('');
  let busca = $state<Progresso | null>(null);
  let timerBusca: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => {
    clearTimeout(timerBusca);
  });

  async function carregar() {
    try {
      const filtro = { situacao: null, texto: texto || null };
      const [todos, fora] = await Promise.all([chamar('edital_painel', { filtro }), chamar('edital_painel', { filtro: { ...filtro, situacao: 'descartado' } })]);
      [p, descartados] = [todos, fora.editais];
    } catch (e) {
      tratarErro(e);
    }
  }
  async function acompanhar(avisar = false) {
    clearTimeout(timerBusca);
    try {
      busca = await chamar('edital_busca', { cancelar: false });
      if (busca.ativo) timerBusca = setTimeout(() => acompanhar(true), 1500);
      else if (avisar) {
        if (busca.erro) toast.erro(busca.erro);
        else if (busca.resultado) toast.ok(busca.resultado);
        carregar();
      }
    } catch {
      /* sem banco */
    }
  }
  onMount(() => {
    carregar();
    acompanhar();
  });
  async function buscar() {
    if (await executar('edital_buscar', {})) acompanhar(true);
  }
  /** Os editais da aba; as abas filtram aqui, para mostrar a contagem. */
  const editais = $derived(!p ? [] : situacao === 'descartado' ? descartados : p.editais.filter((e) => !situacao || e.situacao === situacao));
  const abas = $derived([
    { id: '', rotulo: 'Novos e com interesse', contagem: p?.editais.length ?? 0 },
    { id: 'novo', rotulo: 'Novos', contagem: (p?.editais ?? []).filter((e) => e.situacao === 'novo').length },
    { id: 'interesse', rotulo: 'Com interesse', contagem: (p?.editais ?? []).filter((e) => e.situacao === 'interesse').length },
    { id: 'descartado', rotulo: 'Descartados', contagem: descartados.length },
  ]);

  // ---- configuração
  let abrirConfig = $state(false);
  let cfg = $state({ ufs: '', palavras: '', modalidades: [] as number[], dias: 60 });
  function editarConfig() {
    if (!p) return;
    cfg = { ufs: p.config.ufs.join(', '), palavras: p.config.palavras.join('\n'), modalidades: [...p.config.modalidades], dias: Number(p.config.dias) };
    abrirConfig = true;
  }
  const formConfig = new Formulario(async () => {
    const c: ConfigEditais = { ufs: cfg.ufs.toUpperCase().split(/[^A-Z]+/).filter(Boolean), palavras: cfg.palavras.split(/[\n,;]+/).map((x) => x.trim()).filter(Boolean), modalidades: cfg.modalidades, dias: Number(cfg.dias) as unknown as ConfigEditais['dias'] };
    await chamar('edital_config_salvar', { config: c });
    toast.ok('Busca configurada');
    abrirConfig = false;
    carregar();
  });

  // ---- interesse
  let servicos = $state<Servico[]>([]);
  let alvo = $state<Edital | null>(null);
  let abrirInteresse = $state(false);
  let di = $state({ servico_id: '', valor: '' });
  function interesse(e: Edital) {
    alvo = e;
    di = { servico_id: '', valor: '' };
    abrirInteresse = true;
    chamar('servico_listar').then((s) => (servicos = s)).catch(() => {});
  }
  const formInteresse = new Formulario(async () => {
    if (!alvo) return;
    const op = await chamar('edital_interesse', { numero: alvo.numero, dados: { servico_id: di.servico_id ? Number(di.servico_id) : null, valor_estimado: paraDecimal(di.valor) } });
    toast.ok(`Oportunidade ${op.codigo} criada`);
    abrirInteresse = false;
    ir(`/oportunidades/${op.id}`);
  });
  async function descartar(e: Edital) {
    if (await executar('edital_descartar', { numeros: [e.numero], motivo: null }, 'Edital descartado')) carregar();
  }
</script>

<MoldeLista titulo="Licitações" semFicha
  explicacao="Editais com proposta aberta no PNCP cujo objeto fala dos seus serviços; “Interesse” cria a oportunidade com origem licitação."
  bind:busca={texto} dicaBusca="Buscar por objeto, órgão ou cidade" onbuscar={carregar} {abas} bind:aba={situacao}>
  {#snippet numeros()}
    {#if p}
      <p class="t-legenda text-texto-3">
        {p.config.ufs.join(', ')} · {p.config.modalidades.map((m) => MODALIDADES[m] ?? m).join(', ')} · propostas até {p.config.dias} dias · {p.config.palavras.length} palavras ·
        {p.buscado_em ? `última busca ${relativo(p.buscado_em)}` : 'ainda não buscou'}
      </p>
    {/if}
  {/snippet}
  {#snippet outras()}<button class="btn" onclick={editarConfig}>O que buscar</button>{/snippet}
  {#snippet acao()}
    {#if busca?.ativo}
      <button class="btn" onclick={() => chamar('edital_busca', { cancelar: true }).then(() => acompanhar(true))}>Parar ({busca.feito}/{busca.total})</button>
    {:else}
      <button class="btn btn-primario" onclick={buscar}>Buscar agora</button>
    {/if}
  {/snippet}
  {#snippet resumo()}{inteiro(editais.length)} edital(is){/snippet}
    {#if !p}
      <Carregando />
    {:else if !editais.length}
      <Vazio titulo="Nenhum edital aqui" texto={p.buscado_em ? 'Nenhum edital aberto com as suas palavras. Ajuste em "O que buscar".' : 'Clique em "Buscar agora" (leva de 1 a 3 minutos).'} />
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Encerra</th><th>Órgão</th><th>Objeto</th><th class="num">Estimado</th><th></th></tr></thead>
          <tbody>
            {#each editais as e (e.numero)}
              <tr>
                <td class="whitespace-nowrap t-legenda">{e.encerra_em ? dataHora(e.encerra_em) : '—'}<div class="text-texto-3">{e.encerra_em ? relativo(e.encerra_em) : ''}</div></td>
                <td class="t-legenda"><div class="font-medium">{e.orgao}</div><div class="text-texto-3">{e.municipio ?? ''}{e.uf ? `/${e.uf}` : ''} · {e.modalidade}</div></td>
                <td>
                  <div class="line-clamp-3 max-w-xl t-legenda" title={e.objeto}>{e.objeto}</div>
                  <div class="mt-0.5 flex flex-wrap gap-1">{#each e.palavras as w (w)}<Badge texto={w} tom="azul" />{/each}</div>
                  {#if e.oportunidade_id}<a class="link t-legenda" href="#/oportunidades/{e.oportunidade_id}">{e.oportunidade_codigo}</a>{/if}
                  {#if e.situacao === 'descartado' && e.motivo}<div class="t-legenda text-texto-3">{e.motivo}</div>{/if}
                </td>
                <td class="num t-legenda">{e.valor ? moeda(e.valor) : '—'}</td>
                <td><div class="flex flex-col items-end gap-1">
                  {#if e.link}<button class="btn btn-sm" onclick={() => e.link && abrirLink(e.link)}>Abrir edital</button>{/if}
                  {#if e.situacao === 'novo'}
                    <button class="btn btn-sm" onclick={() => interesse(e)}>Interesse</button>
                    <button class="btn btn-sm btn-fantasma" onclick={() => descartar(e)}>Descartar</button>
                  {:else if e.situacao === 'descartado'}
                    <button class="btn btn-sm" onclick={() => executar('edital_reabrir', { numero: e.numero }, 'Edital reaberto').then(carregar)}>Reabrir</button>
                  {/if}
                </div></td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
</MoldeLista>

<FormModal bind:aberto={abrirConfig} titulo="O que buscar no PNCP" form={formConfig} rotulo="Salvar">
  <Campo rotulo="UFs" dica="ex.: MG, RJ, SP" erro={formConfig.de('ufs', 'Ao menos uma UF')}><input class="input uppercase" bind:value={cfg.ufs} /></Campo>
  <Campo rotulo="Propostas que encerram em até (dias)"><input class="input w-24" type="number" min="7" max="180" bind:value={cfg.dias} /></Campo>
  <div class="inteiro">
    <div class="rotulo">Modalidades</div>
    <div class="flex flex-wrap gap-3 t-texto">
      {#each Object.entries(MODALIDADES) as [k, v] (k)}
        <label class="flex items-center gap-1.5"><input type="checkbox" checked={cfg.modalidades.includes(Number(k))} onchange={() => (cfg.modalidades = cfg.modalidades.includes(Number(k)) ? cfg.modalidades.filter((m) => m !== Number(k)) : [...cfg.modalidades, Number(k)])} />{v}</label>
      {/each}
    </div>
  </div>
  <Campo rotulo="Palavras no objeto (uma por linha)" classe="inteiro" dica="sem diferença de acento e maiúsculas; o edital entra se tiver qualquer uma" erro={formConfig.de('palavras', 'Ao menos uma palavra')}>
    <textarea class="input font-mono t-legenda" rows="8" bind:value={cfg.palavras}></textarea>
  </Campo>
</FormModal>

<FormModal bind:aberto={abrirInteresse} titulo="Interesse no edital" form={formInteresse} rotulo="Criar oportunidade">
  {#if alvo}
    <p class="inteiro t-legenda text-texto-2">{alvo.orgao} — {alvo.objeto.slice(0, 200)}{alvo.objeto.length > 200 ? '…' : ''}</p>
    <Campo rotulo="Serviço do catálogo" obrigatorio erro={formInteresse.de('servico_id', 'Escolha o serviço')}>
      <select class="input" bind:value={di.servico_id}><option value="">Escolha…</option>{#each servicos as s (s.id)}<option value={String(s.id)}>{s.nome}</option>{/each}</select>
    </Campo>
    <Campo rotulo="Valor da sua proposta" dica={alvo.valor ? `vazio: o estimado (${moeda(alvo.valor)})` : 'opcional'}><input class="input" bind:value={di.valor} /></Campo>
  {/if}
</FormModal>
