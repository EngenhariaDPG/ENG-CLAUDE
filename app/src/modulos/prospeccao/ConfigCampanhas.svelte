<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import type { ConfigCampanhas, Preferencias } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import FaixasCapital from './FaixasCapital.svelte';

  let cfg = $state<ConfigCampanhas | null>(null);
  let avancado = $state(false);

  async function entrarNasRedes() {
    await executar('redes_entrar', {}, 'Abri o navegador: entre com a conta do escritório no Instagram e no Facebook e feche a janela');
  }

  onMount(async () => {
    try {
      cfg = (await chamar('sistema_preferencias')).campanhas;
    } catch (e) {
      tratarErro(e);
    }
  });

  async function salvar() {
    if (!cfg) return;
    const r = await executar('sistema_preferencias_salvar', {
      campanhas: {
        ...cfg,
        nota_minima: Number(cfg.nota_minima),
        intervalo_site_s: Number(cfg.intervalo_site_s) || 3,
        paginas_por_site: Number(cfg.paginas_por_site) || 3,
        resultados_lidos: Math.max(0, Math.min(5, Number(cfg.resultados_lidos) || 0)),
        navegador: cfg.navegador || null,
        url_busca: cfg.url_busca || null,
      },
    }, 'Configuração das campanhas salva');
    if (r) cfg = r.campanhas;
  }
</script>

<section class="card mb-4" id="campanhas">
  <div class="card-titulo">Campanhas <span class="font-normal text-texto-3">pesquisa dos leads e mensagens</span></div>
  {#if !cfg}
    <Carregando />
  {:else}
    <form class="space-y-4 p-4" onsubmit={(e) => { e.preventDefault(); salvar(); }}>
      <div class="grid gap-4 sm:grid-cols-2">
        <Campo rotulo="Nota mínima para gerar mensagens: {cfg.nota_minima}" dica="Leads abaixo disso ficam pesquisados, sem mensagens (dá para pedir manualmente). Cada campanha pode ter a sua.">
          <input type="range" min="0" max="100" step="5" class="w-full accent-[var(--acento)]" bind:value={cfg.nota_minima} />
        </Campo>
        <div class="space-y-2 t-texto">
          <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.fila_pausada} /> Pausar a fila (nenhuma campanha é processada)</label>
          <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.pesquisar_web} /> Pesquisar os leads na internet</label>
          <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.usar_navegador} disabled={!cfg.pesquisar_web} /> Usar o Edge/Chrome (lê sites feitos em JavaScript, o Google e o Maps)</label>
        </div>
      </div>
      <div class="space-y-3 rounded-[2px] border border-borda p-3 t-texto">
        <div class="font-medium">Busca na internet</div>
        <div class="grid gap-3 sm:grid-cols-3">
          <Campo rotulo="Buscador" dica="O Google é lido da página, no navegador (sem API). Sem o navegador, vale o DuckDuckGo.">
            <select class="input" bind:value={cfg.buscador} disabled={!cfg.pesquisar_web}>
              <option value="google">Google</option><option value="duckduckgo">DuckDuckGo</option><option value="bing">Bing</option>
            </select>
          </Campo>
          <Campo rotulo="Primeiros resultados abertos" dica="Além do site da empresa, quantos dos primeiros resultados da busca o Eng abre e lê (0 a 5). Só dão contato as páginas que trazem o CNPJ da empresa.">
            <input class="input" type="number" min="0" max="5" bind:value={cfg.resultados_lidos} disabled={!cfg.pesquisar_web} />
          </Campo>
          <div class="space-y-2 pt-5">
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.ler_maps} disabled={!cfg.pesquisar_web || !cfg.usar_navegador} /> Ler o Google Maps (telefone, endereço, site)</label>
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.mostrar_navegador} disabled={!cfg.pesquisar_web || !cfg.usar_navegador} /> Mostrar a janela do navegador</label>
          </div>
        </div>
        <p class="t-legenda text-texto-3">
          O Eng pesquisa no ritmo de uma pessoa: ao menos 20 segundos entre buscas no Google e respeita o robots.txt dos sites.
          Se o Google pedir "não sou um robô": com a janela visível, resolva lá e a pesquisa continua sozinha; sem janela, o Eng busca no DuckDuckGo por 20 minutos e volta ao Google depois.
          A leitura da página do Google e do Maps não é um uso previsto pelos termos do Google; use para o volume do escritório.
        </p>
      </div>
      <div class="space-y-2 rounded-[2px] border border-borda p-3 t-texto">
        <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.redes_com_login} disabled={!cfg.pesquisar_web} /> No Raio-X, ler o Instagram e o Facebook da empresa com a conta do escritório</label>
        <p class="t-legenda text-texto-3">
          Use uma conta do escritório, nunca a pessoal. O Eng só lê (não segue, não curte, não manda mensagem), uma empresa por vez, com um minuto entre perfis, e para na primeira verificação.
          Sem login as redes mostram quase nada.
        </p>
        <button type="button" class="btn btn-sm" onclick={entrarNasRedes}>Entrar nas redes com a conta do escritório</button>
      </div>
      <button type="button" class="link t-legenda" onclick={() => (avancado = !avancado)}>{avancado ? 'Esconder' : 'Mostrar'} opções avançadas</button>
      {#if avancado}
        <div class="grade-form">
          <Campo rotulo="Segundos entre acessos ao mesmo site"><input class="input" type="number" min="1" bind:value={cfg.intervalo_site_s} /></Campo>
          <Campo rotulo="Páginas lidas por site"><input class="input" type="number" min="1" max="6" bind:value={cfg.paginas_por_site} /></Campo>
          <Campo rotulo="Navegador" dica="Vazio = procura o Edge e o Chrome"><input class="input" bind:value={cfg.navegador} placeholder="C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe" /></Campo>
          <Campo rotulo="Buscador próprio" dica="Endereço com {'{q}'}; vazio = o buscador escolhido acima"><input class="input" bind:value={cfg.url_busca} placeholder="https://html.duckduckgo.com/html/?q={'{q}'}" /></Campo>
        </div>
      {/if}
      <div class="flex justify-end"><button class="btn btn-primario">Salvar</button></div>
    </form>
  {/if}
</section>

<!-- fase 25 (F25-R02): as faixas de capital social do filtro da campanha e da Base da Receita -->
<div class="mt-4"><FaixasCapital /></div>
