<script lang="ts">
  // Raio-X de oportunidades (2.12, ADR 0021): notícias + catálogo de serviços + clientes e leads (com o Raio-X de cada
  // um) → oportunidades sugeridas. Aceitar vira oportunidade ou tarefa; descartar ensina o que não interessa.
  import { onMount } from 'svelte';
  import { abrirLink, chamar, executar, tratarErro } from '$lib/api';
  import { data, dataHora, relativo } from '$lib/formato';
  import type { ConfiguracaoRadar, NoticiaRadar, ResumoRadar, SugestaoRadar } from '$lib/tipos';
  import CartaoSugestao from '../CartaoSugestao.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let aba = $state('nova');
  let sugestoes = $state<SugestaoRadar[] | null>(null);
  let noticias = $state<NoticiaRadar[] | null>(null);
  let cfg = $state<ConfiguracaoRadar | null>(null);
  let rodando = $state(false);
  let resumo = $state<ResumoRadar | null>(null);
  let nova = $state({ nome: '', tipo: 'busca' as 'busca' | 'rss', endereco: '' });

  async function carregarCfg() {
    try {
      cfg = await chamar('radar_configuracao', {});
    } catch (e) {
      tratarErro(e);
    }
  }
  async function carregar() {
    try {
      if (aba === 'noticias') noticias = await chamar('radar_noticias', { limite: 150 });
      else if (aba !== 'fontes') sugestoes = await chamar('radar_listar', { situacao: aba, limite: 200 });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregarCfg);
  $effect(() => {
    void aba;
    sugestoes = null;
    carregar();
  });

  async function atualizar() {
    rodando = true;
    resumo = await executar('radar_atualizar', {});
    rodando = false;
    await Promise.all([carregar(), carregarCfg()]);
  }
  async function salvarFonte() {
    if (await executar('radar_fonte_salvar', { dados: { ...nova, ativo: true } }, 'Fonte incluída')) {
      nova = { nome: '', tipo: 'busca', endereco: '' };
      carregarCfg();
    }
  }
  async function arquivarFonte(id: number) {
    if (await executar('radar_fonte_arquivar', { id }, 'Fonte arquivada')) carregarCfg();
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4 flex flex-wrap items-end justify-between gap-3">
    <div>
      <h1 class="titulo-pagina">Raio-X de oportunidades</h1>
      <p class="sub">O Eng lê as notícias, cruza com o seu catálogo de serviços, seus clientes e leads (e o Raio-X de cada um) e sugere onde há trabalho.</p>
    </div>
    <div class="flex items-center gap-3">
      {#if cfg}<span class="text-[12px] text-texto-3">{cfg.ultima_rodada ? `Última leitura ${relativo(cfg.ultima_rodada)}` : 'Ainda não rodou'} · {cfg.noticias_semana} notícias na semana</span>{/if}
      <button class="btn btn-primario" disabled={rodando} onclick={atualizar}><Icone nome="recarregar" tamanho={14} />{rodando ? 'Lendo notícias…' : 'Atualizar agora'}</button>
    </div>
  </div>

  {#if resumo}
    <div class="mb-4 rounded-[2px] border border-borda bg-superficie-2 px-3 py-2 text-[12px] text-texto-2">
      {resumo.buscas} buscas · {resumo.noticias_novas} notícias novas · {resumo.analisadas} analisadas · <b class="text-texto">{resumo.sugestoes_novas} oportunidades novas</b>{resumo.com_ia ? ` (${resumo.com_ia} com a IA)` : ''}
      {#if resumo.erros.length}<div class="mt-1 text-alerta">{resumo.erros.slice(0, 3).join(' · ')}{resumo.erros.length > 3 ? ` (+${resumo.erros.length - 3})` : ''}</div>{/if}
    </div>
  {/if}

  <Abas abas={[
    { id: 'nova', rotulo: 'Novas' },
    { id: 'aceita', rotulo: 'Aceitas' },
    { id: 'descartada', rotulo: 'Descartadas' },
    { id: 'noticias', rotulo: 'Notícias lidas', contagem: cfg?.noticias },
    { id: 'fontes', rotulo: 'Fontes e palavras' },
  ]} bind:atual={aba} />

  <div class="mt-4">
    {#if aba === 'fontes'}
      {#if !cfg}
        <Carregando />
      {:else}
        <section class="card mb-4">
          <div class="card-titulo">Suas fontes <span class="font-normal text-texto-3">sites com RSS ou palavras para buscar no Google Notícias</span></div>
          {#if cfg.fontes.length}
            <ul class="divide-y divide-borda">
              {#each cfg.fontes as f (f.id)}
                <li class="flex items-center gap-3 px-4 py-2">
                  <Badge texto={f.tipo === 'rss' ? 'RSS' : 'Busca'} tom={f.tipo === 'rss' ? 'cinza' : 'azul'} />
                  <div class="min-w-0 flex-1"><div class="text-[13px] font-medium">{f.nome}</div><div class="truncate text-[11px] text-texto-3">{f.endereco}</div></div>
                  <button class="btn btn-sm" onclick={() => arquivarFonte(f.id)}>Arquivar</button>
                </li>
              {/each}
            </ul>
          {/if}
          <div class="flex flex-wrap items-end gap-2 border-t border-borda px-4 py-3">
            <label class="flex flex-col gap-1 text-[12px] text-texto-2">Nome<input class="input w-48" bind:value={nova.nome} placeholder="Tribuna de Minas" /></label>
            <label class="flex flex-col gap-1 text-[12px] text-texto-2">Tipo
              <select class="input w-36" bind:value={nova.tipo}><option value="busca">Palavras</option><option value="rss">Feed RSS</option></select>
            </label>
            <label class="flex min-w-60 flex-1 flex-col gap-1 text-[12px] text-texto-2">{nova.tipo === 'rss' ? 'Endereço do feed' : 'Palavras da busca'}
              <input class="input" bind:value={nova.endereco} placeholder={nova.tipo === 'rss' ? 'https://site.com.br/feed' : 'nova fábrica Zona da Mata'} />
            </label>
            <button class="btn btn-primario" disabled={!nova.nome.trim() || !nova.endereco.trim()} onclick={salvarFonte}>Incluir</button>
          </div>
        </section>
        <section class="card">
          <div class="card-titulo">Buscas automáticas <span class="font-normal text-texto-3">saem do seu catálogo, da sua cidade e dos seus maiores clientes</span></div>
          <table class="tabela">
            <thead><tr><th>Busca</th><th>Por quê</th></tr></thead>
            <tbody>
              {#each cfg.buscas as b, i (i)}
                <tr><td class="text-[13px]">{b.texto}</td><td class="text-[12px] text-texto-2">{b.motivo}</td></tr>
              {/each}
            </tbody>
          </table>
        </section>
      {/if}
    {:else if aba === 'noticias'}
      {#if !noticias}
        <Carregando />
      {:else if !noticias.length}
        <p class="px-4 py-10 text-center text-[13px] text-texto-3">Nenhuma notícia lida ainda. Clique em Atualizar agora.</p>
      {:else}
        <section class="card">
          <table class="tabela">
            <thead><tr><th>Notícia</th><th>Temas</th><th class="num">Pontos</th><th>Data</th></tr></thead>
            <tbody>
              {#each noticias as n (n.id)}
                <tr class="clicavel" onclick={() => abrirLink(n.url)}>
                  <td>
                    <div class="text-[13px]">{n.titulo}</div>
                    <div class="text-[11px] text-texto-3">{n.veiculo ?? ''}{n.origem ? ` · busca: ${n.origem}` : ''}</div>
                  </td>
                  <td class="text-[12px] text-texto-2">{n.temas.join(', ')}</td>
                  <td class="num text-[12px]">{n.pontos}</td>
                  <td class="text-[12px] whitespace-nowrap text-texto-2">{n.publicada_em ? data(n.publicada_em.slice(0, 10)) : dataHora(n.coletada_em)}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        </section>
      {/if}
    {:else if !sugestoes}
      <Carregando />
    {:else if !sugestoes.length}
      <p class="px-4 py-10 text-center text-[13px] text-texto-3">
        {aba === 'nova' ? 'Nenhuma oportunidade nova. O Eng lê as notícias a cada 6 horas; você pode rodar agora.' : aba === 'aceita' ? 'Nenhuma sugestão aceita ainda.' : 'Nada descartado.'}
      </p>
    {:else}
      <section class="card divide-y divide-borda">
        {#each sugestoes as s (s.id)}<CartaoSugestao {s} onmudou={carregar} />{/each}
      </section>
    {/if}
  </div>
</div>
