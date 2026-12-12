<script lang="ts">
  // Configurações do Eng ERP — a engrenagem da barra do topo (1.4, ADR 0049). Uma lista à esquerda e
  // uma página por vez, como no Eng CRM 2.42. Juntou o que antes ficava em "Cadastros" e "Sistema":
  // dados da empresa, catálogo de serviços, custo da hora, a integração com o Eng CRM, a IA local, o
  // backup e a tela inicial. Cada página que tinha caminho próprio continua nele (`/empresa`,
  // `/catalogo`, `/custo-hora`, `/crm`); as outras abrem com `/config?secao=<id>`.
  import { abrirAssistente } from '../assistente.svelte';
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { Backups } from '../gerado/api';
  import { rota } from '$lib/rota.svelte';
  import { data as dataBr, tamanho } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import IaLocal from './IaLocal.svelte';
  import Empresa from './Empresa.svelte';
  import Catalogo from './Catalogo.svelte';
  import CustosHora from './CustosHora.svelte';
  import EngCrm from './EngCrm.svelte';
  import Financeiro from './Financeiro.svelte';
  import ConfigInspecoes from './equipamentos/ConfigInspecoes.svelte';
  import ConfigMapas from './obra/ConfigMapas.svelte';
  import ConfigCampo from './equipamentos/ConfigCampo.svelte';
  import { escolherTelaInicial, telaInicial, TELAS_INICIAIS, type TelaInicial } from '../recentes';

  // `pagina` vem da rota (`/catalogo` → 'catalogo'); sem ela, vale o `?secao=` do link
  let { pagina }: { pagina?: string } = $props();

  type Item = { id: string; rotulo: string; caminho?: string };
  /** A lista lateral, em grupos. */
  const BASE: { titulo: string; itens: Item[] }[] = [
    {
      titulo: 'Empresa',
      itens: [
        { id: 'empresa', rotulo: 'Dados da empresa', caminho: '/empresa' },
        { id: 'catalogo', rotulo: 'Catálogo de serviços', caminho: '/catalogo' },
        { id: 'custo-hora', rotulo: 'Custo da hora', caminho: '/custo-hora' },
        // fase 8 (F8-R09): tipos de equipamento, campos próprios, checklist modelo, aviso e relatório
        { id: 'inspecoes', rotulo: 'Inspeções' },
        { id: 'campo', rotulo: 'Eng Campo (celular)' },
        // fase 22 (F22-R03): o fornecedor da imagem de satélite da ficha da obra e as chaves
        { id: 'mapas', rotulo: 'Mapas e satélite' },
      ],
    },
    {
      titulo: 'Programa',
      itens: [
        { id: 'inicio', rotulo: 'Tela inicial' },
        { id: 'crm', rotulo: 'Integração com o Eng CRM', caminho: '/crm' },
        { id: 'ia', rotulo: 'IA local' },
        { id: 'backup', rotulo: 'Backup' },
        { id: 'primeira', rotulo: 'Primeira abertura' },
      ],
    },
  ];

  // F3-R12: com o complemento Financeiro ligado, as contas e o plano de contas dele moram aqui
  let comFinanceiro = $state(false);
  const GRUPOS = $derived(
    comFinanceiro ? [...BASE, { titulo: 'Financeiro', itens: [{ id: 'financeiro', rotulo: 'Contas e plano de contas' }] }] : BASE,
  );
  const atual = $derived(pagina ?? rota.consulta.get('secao') ?? 'empresa');
  const hrefDe = (i: Item) => '#' + (i.caminho ?? `/config?secao=${i.id}`);

  // ---------------------------------------------------------------- tela inicial (1.4)
  let inicio = $state<TelaInicial>(telaInicial());
  function trocarInicio(t: TelaInicial) {
    inicio = t;
    escolherTelaInicial(t);
    toast.ok('Tela inicial guardada: vale da próxima vez que abrir o Eng ERP');
  }

  // ---------------------------------------------------------------- backup
  let b = $state<Backups | null>(null);
  let fazendo = $state(false);
  onMount(async () => {
    chamar('complemento_status').then((s) => (comFinanceiro = s.ligado && !!s.telas), () => {});
    try {
      b = await chamar('backup_listar');
    } catch (e) {
      tratarErro(e);
    }
  });
  async function fazer() {
    fazendo = true;
    const r = await executar('backup_fazer', {}, 'Backup feito');
    if (r) b = r;
    fazendo = false;
  }
</script>

<div class="flex min-h-full">
  <aside class="sticky top-0 flex max-h-[calc(100vh-4.25rem)] w-60 shrink-0 flex-col self-start overflow-y-auto border-r border-borda px-3 py-5">
    <h1 class="mb-3 px-2 t-pagina font-semibold">Configurações</h1>
    <nav class="flex flex-col gap-3" aria-label="Configurações">
      {#each GRUPOS as g (g.titulo)}
        <div>
          <div class="px-2 pb-1 t-legenda font-semibold tracking-wider text-texto-3 uppercase">{g.titulo}</div>
          {#each g.itens as i (i.id)}
            <a href={hrefDe(i)} aria-current={atual === i.id ? 'page' : undefined}
              class="block rounded-[2px] px-2 py-1.5 t-texto {atual === i.id ? 'bg-acento-suave text-acento' : 'text-texto-2 hover:bg-superficie-2 hover:text-texto'}">
              {i.rotulo}
            </a>
          {/each}
        </div>
      {/each}
      <a href="#/ajuda" class="block rounded-[2px] px-2 py-1.5 t-texto text-texto-2 hover:bg-superficie-2 hover:text-texto">Ajuda e manual (F1)</a>
    </nav>
  </aside>

  <div class="min-w-0 flex-1">
    {#if atual === 'empresa'}<Empresa />
    {:else if atual === 'catalogo'}<Catalogo />
    {:else if atual === 'custo-hora'}<CustosHora />
    {:else if atual === 'crm'}<EngCrm />
    {:else if atual === 'inspecoes'}<ConfigInspecoes />
    {:else if atual === 'campo'}<ConfigCampo />
    {:else if atual === 'mapas'}<div class="max-w-4xl px-6 py-5"><ConfigMapas /></div>
    {:else if atual === 'financeiro'}
      <div class="max-w-5xl px-6 py-5">
        <h2 class="mb-3 t-cartao font-semibold">Financeiro: contas e plano de contas</h2>
        <Financeiro pagina="cadastros" />
      </div>
    {:else}
      <div class="max-w-4xl space-y-4 px-6 py-5">
        {#if atual === 'inicio'}
          <section class="card" id="inicio">
            <div class="card-titulo">Tela inicial <span class="font-normal text-texto-3">o que abre primeiro neste computador</span></div>
            <div class="space-y-2 p-4 t-texto">
              {#each TELAS_INICIAIS as [t, rotulo] (t)}
                <label class="flex items-center gap-2"><input type="radio" name="inicio" checked={inicio === t} onchange={() => trocarInicio(t)} /> {rotulo}</label>
              {/each}
              <p class="pt-1 t-legenda text-texto-3">Se o último projeto aberto foi arquivado, abre a lista de projetos. Quando a primeira tela não é o Hoje, o sininho no alto mostra o que precisa de você.</p>
            </div>
          </section>
        {:else if atual === 'ia'}
          <IaLocal />
        {:else if atual === 'primeira'}
          <!-- F7-R05: refazer o assistente da primeira abertura -->
          <section class="card" id="primeira">
            <div class="card-titulo">Primeira abertura</div>
            <div class="space-y-3 p-4 t-texto">
              <p class="t-legenda text-texto-2">O assistente pede a empresa, o custo da hora, o catálogo, os clientes e a tela inicial. Abrir de novo não apaga nada: cada passo mostra o que já existe.</p>
              <button class="btn" onclick={abrirAssistente}>Abrir o assistente</button>
            </div>
          </section>
        {:else}
          <section class="card" id="backup">
            <div class="card-titulo">Backup</div>
            {#if !b}
              <Carregando />
            {:else}
              <div class="space-y-3 p-4 t-texto">
                <p class="t-legenda text-texto-2">
                  {b.automatico ? 'O backup automático roda uma vez por dia com o programa aberto.' : 'O backup automático está desligado.'}
                  Os arquivos ficam em <span class="font-mono">{b.pasta}</span>.
                </p>
                <button class="btn" disabled={fazendo} onclick={fazer}>{fazendo ? 'Fazendo o backup…' : 'Fazer backup agora'}</button>
                {#if b.arquivos.length}
                  <table class="tabela">
                    <thead><tr><th>Dia</th><th>Arquivo</th><th class="text-right">Tamanho</th></tr></thead>
                    <tbody>
                      {#each b.arquivos.slice(0, 10) as a (a.caminho)}
                        <tr><td class="whitespace-nowrap">{dataBr(a.data ?? null)}</td><td class="font-mono t-legenda">{a.nome}</td><td class="text-right">{tamanho(a.bytes)}</td></tr>
                      {/each}
                    </tbody>
                  </table>
                {/if}
              </div>
            {/if}
          </section>
        {/if}
      </div>
    {/if}
  </div>
</div>
