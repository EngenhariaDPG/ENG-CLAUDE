<script lang="ts">
  // Configurações: quais obras trazer da base do CNO (as cidades, as situações e desde quando começaram) e o ponto de
  // onde as rotas saem (escolhido com um clique no mapa). Mostra onde ficam os dados do programa.
  import { toast } from '$lib/toast.svelte';
  import { chamar, tratarErro } from '../api';
  import type { Config, Faixa, SituacaoCno } from '../gerado/api';
  import { app } from '../estado.svelte';
  import MapaObras from '../MapaObras.svelte';
  import { NOME_SITUACAO } from '../obras';

  const UFS = 'AC AL AM AP BA CE DF ES GO MA MG MS MT PA PB PE PI PR RJ RN RO RR RS SC SE SP TO'.split(' ');
  const SITUACOES: SituacaoCno[] = ['ativa', 'paralisada', 'suspensa', 'encerrada'];

  let cfg = $state<Config | null>(null);
  let cidade = $state('');
  let uf = $state('MG');
  let escolhendo = $state(false);
  let salvando = $state(false);

  $effect(() => {
    chamar('config_ler').then((c) => (cfg = c)).catch(tratarErro);
  });

  function adicionar() {
    if (!cfg || cidade.trim().length < 2) return;
    cfg.cidades = [...cfg.cidades, { cidade: cidade.trim(), uf }];
    cidade = '';
  }

  /** Uma faixa nova antes da última, com o dobro do limite da anterior (o Denys ajusta). */
  function adicionarFaixa(l: Faixa[]): Faixa[] {
    const anterior = l.length > 1 ? (l[l.length - 2].ate ?? 0) : 0;
    const nova: Faixa = { nome: `Faixa ${l.length + 1}`, ate: anterior ? anterior * 2 : 1000 };
    return [...l.slice(0, -1), nova, l[l.length - 1]];
  }

  function situacao(s: SituacaoCno, marcada: boolean) {
    if (!cfg) return;
    cfg.situacoes = marcada ? [...cfg.situacoes, s] : cfg.situacoes.filter((x) => x !== s);
  }

  async function salvar() {
    if (!cfg) return;
    salvando = true;
    try {
      cfg = await chamar('config_salvar', { config: { ...cfg, inicio_desde: cfg.inicio_desde || null } });
      app.faixas = cfg.faixas;
      app.tamanho = { modo: 'todos' };
      toast.ok('Configurações salvas. Clique em "Atualizar a base" para trazer as obras.');
    } catch (e) {
      tratarErro(e);
    } finally {
      salvando = false;
    }
  }
</script>

<div class="max-w-4xl space-y-5 px-6 py-5" data-tela-config>
  <div>
    <h1 class="t-pagina font-semibold">Configurações</h1>
    <p class="t-texto text-texto-2">Quais obras trazer do Cadastro Nacional de Obras e de onde as rotas saem.</p>
  </div>
  {#if cfg}
    <section class="card space-y-3 p-4">
      <h2 class="t-cartao font-semibold">Cidades</h2>
      <div class="flex flex-wrap gap-2" data-cidades>
        {#each cfg.cidades as c, i (`${c.cidade}|${c.uf}`)}
          <span class="inline-flex items-center gap-1.5 rounded-[2px] border border-borda px-2 py-1 t-texto">
            {c.cidade}/{c.uf}
            <button class="text-texto-3 hover:text-perigo" aria-label="Tirar {c.cidade}" onclick={() => cfg && (cfg.cidades = cfg.cidades.filter((_, k) => k !== i))}>×</button>
          </span>
        {:else}
          <span class="t-legenda text-texto-2">Nenhuma cidade ainda.</span>
        {/each}
      </div>
      <form class="flex flex-wrap items-end gap-2" onsubmit={(e) => { e.preventDefault(); adicionar(); }}>
        <label class="t-legenda"><span class="rotulo">Cidade</span><input class="input w-64" bind:value={cidade} placeholder="Juiz de Fora" data-cidade /></label>
        <label class="t-legenda"><span class="rotulo">UF</span>
          <select class="input w-20" bind:value={uf} data-uf>{#each UFS as u (u)}<option>{u}</option>{/each}</select></label>
        <button class="btn" type="submit" data-adicionar-cidade>Adicionar</button>
      </form>
    </section>
    <section class="card space-y-3 p-4">
      <h2 class="t-cartao font-semibold">Quais obras</h2>
      <div class="flex flex-wrap gap-4 t-texto">
        {#each SITUACOES as s (s)}
          <label class="flex items-center gap-2"><input type="checkbox" checked={cfg.situacoes.includes(s)} onchange={(e) => situacao(s, e.currentTarget.checked)} /> {NOME_SITUACAO[s]}</label>
        {/each}
      </div>
      <label class="block t-legenda"><span class="rotulo">Só as que começaram desde (vazio = todas)</span>
        <input class="input w-44" type="date" bind:value={cfg.inicio_desde} data-inicio-desde /></label>
    </section>
    <section class="card space-y-3 p-4" data-faixas>
      <h2 class="t-cartao font-semibold">Faixas de tamanho (m²)</h2>
      <p class="t-legenda text-texto-2">Separam as obras pela área do CNO, no filtro "Tamanho" da lista e do mapa. A última faixa não tem limite.</p>
      {#each cfg.faixas as f, i (i)}
        <div class="flex flex-wrap items-center gap-2">
          <input class="input w-48" maxlength="30" bind:value={f.nome} aria-label="Nome da faixa {i + 1}" data-faixa-nome />
          {#if i < cfg.faixas.length - 1}
            <span class="t-legenda text-texto-2">até</span>
            <input class="input w-28" type="number" min="1" step="1" aria-label="Até quantos m² (faixa {i + 1})"
              value={f.ate ?? ''} onchange={(e) => (f.ate = e.currentTarget.value === '' ? null : Number(e.currentTarget.value))} data-faixa-ate />
            <span class="t-legenda text-texto-2">m²</span>
          {:else}
            <span class="t-legenda text-texto-2">acima de {cfg.faixas[i - 1]?.ate?.toLocaleString('pt-BR') ?? '0'} m²</span>
          {/if}
          {#if cfg.faixas.length > 1}
            <button class="btn btn-sm btn-fantasma" aria-label="Tirar a faixa {f.nome}" onclick={() => cfg && (cfg.faixas = cfg.faixas.filter((_, k) => k !== i))}>Tirar</button>
          {/if}
        </div>
      {/each}
      {#if cfg.faixas.length < 8}
        <button class="btn btn-sm" onclick={() => cfg && (cfg.faixas = adicionarFaixa(cfg.faixas))} data-adicionar-faixa>Adicionar faixa</button>
      {/if}
    </section>
    <section class="card space-y-3 p-4">
      <h2 class="t-cartao font-semibold">Ponto de saída das rotas</h2>
      <p class="t-legenda text-texto-2">
        {cfg.partida ? `${cfg.partida.nome}: ${cfg.partida.lat.toFixed(5)}, ${cfg.partida.lon.toFixed(5)}` : 'Sem ponto de saída: a rota começa na primeira obra, e o Google Maps sai de onde você estiver.'}
      </p>
      <div class="flex flex-wrap gap-2">
        <button class="btn" onclick={() => (escolhendo = !escolhendo)} data-escolher-saida>{escolhendo ? 'Fechar o mapa' : 'Escolher no mapa'}</button>
        {#if cfg.partida}<button class="btn btn-fantasma" onclick={() => cfg && (cfg.partida = null)}>Tirar o ponto</button>{/if}
      </div>
      {#if escolhendo}
        <p class="t-legenda text-texto-2">Clique no mapa no lugar de onde você sai (o escritório, a casa).</p>
        <MapaObras obras={[]} partida={cfg.partida ?? null} altura="22rem" escolherPonto
          onponto={(lat, lon) => cfg && (cfg.partida = { nome: cfg.partida?.nome ?? 'Escritório', lat, lon })} />
      {/if}
      {#if cfg.partida}
        <label class="block t-legenda"><span class="rotulo">Nome do ponto</span><input class="input w-64" bind:value={cfg.partida.nome} /></label>
      {/if}
    </section>
    <div class="flex items-center gap-3">
      <button class="btn btn-primario" disabled={salvando} onclick={salvar} data-salvar-config>Salvar</button>
      <span class="t-legenda text-texto-3">Os dados ficam em {app.base?.pasta ?? '…'}</span>
    </div>
  {/if}
</div>
