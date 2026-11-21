<script lang="ts">
  // Configurações — a engrenagem do Eng CRM (2.42, ADR 0049). Antes era uma página comprida com 11
  // links no alto; agora é uma lista lateral agrupada e uma página por vez. O catálogo de serviços e a
  // tabela de obrigações (que antes ficavam no menu "Cadastros") moram aqui também, cada um no seu
  // caminho (`/config/servicos`, `/config/obrigacoes`). Os links antigos `#/config?secao=<id>` continuam
  // valendo: o `id` escolhe a página (e `backup`/`atualizacao` abrem a do Sistema, já na seção certa).
  import { abrirAssistente } from '../assistente.svelte';
  import { tick } from 'svelte';
  import { rota } from '$lib/rota.svelte';
  import type { StatusSistema } from '$lib/tipos';
  import ConfigIa from '../ConfigIa.svelte';
  import ConfigInicio from '../ConfigInicio.svelte';
  import QuadroLigado from '../QuadroLigado.svelte';
  import ConfigIntegracao from '../ConfigIntegracao.svelte';
  import ConfigEscritorio from '../ConfigEscritorio.svelte';
  import ConfigBanco from '../ConfigBanco.svelte';
  import ConfigSistema from '../ConfigSistema.svelte';
  import ConfigReceita from '../../prospeccao/ConfigReceita.svelte';
  import ConfigCampanhas from '../../prospeccao/ConfigCampanhas.svelte';
  import ConfigBasesPublicas from '../../prospeccao/ConfigBasesPublicas.svelte';
  import ConfigComercial from '../../crm/ConfigComercial.svelte';
  import ConfigEmail from '../../prospeccao/ConfigEmail.svelte';
  import ConfigMensagens from '../../prospeccao/ConfigMensagens.svelte';
  import ConfigTreino from '../../prospeccao/ConfigTreino.svelte';
  import ConfigValidacao from '../../prospeccao/ConfigValidacao.svelte';
  import Catalogo from '../../crm/telas/Catalogo.svelte';
  import Exigencias from '../../crm/telas/Exigencias.svelte';

  // `pagina` vem da rota (`/config/servicos` → 'servicos'); sem ela, vale o `?secao=` do link
  let { status, onalterado, pagina }: { status: StatusSistema; onalterado: () => void; pagina?: string } = $props();

  /** Uma página das Configurações; `caminho` para as que têm rota própria (catálogo, obrigações). */
  type Item = { id: string; rotulo: string; caminho?: string };

  /** A lista lateral, agrupada pelo assunto (o que se configura uma vez fica junto). */
  const GRUPOS: { titulo: string; itens: Item[] }[] = [
    {
      titulo: 'Escritório',
      itens: [
        { id: 'escritorio', rotulo: 'Dados do escritório' },
        { id: 'servicos', rotulo: 'Catálogo de serviços', caminho: '/config/servicos' },
        { id: 'obrigacoes', rotulo: 'Obrigações por atividade', caminho: '/config/obrigacoes' },
        { id: 'agenda', rotulo: 'Agenda e vendas' },
      ],
    },
    {
      titulo: 'Contato com clientes',
      itens: [
        { id: 'email', rotulo: 'E-mail (Gmail)' },
        { id: 'mensagens', rotulo: 'Mensagens prontas' },
        { id: 'validacao', rotulo: 'Validação de contatos' },
      ],
    },
    {
      titulo: 'Prospecção',
      itens: [
        { id: 'campanhas', rotulo: 'Campanhas e busca' },
        { id: 'receita', rotulo: 'Base da Receita' },
        { id: 'bases', rotulo: 'Bases públicas' },
        { id: 'treino', rotulo: 'Treino da IA de vendas' },
      ],
    },
    {
      titulo: 'IA e integração',
      itens: [
        { id: 'ia', rotulo: 'IA local' },
        { id: 'integracao', rotulo: 'Integração com o Eng ERP' },
      ],
    },
    {
      titulo: 'Sistema',
      itens: [
        { id: 'inicio', rotulo: 'Tela inicial' },
        { id: 'ligado', rotulo: 'O que está ligado' },
        { id: 'sistema', rotulo: 'Sistema, backup e atualização' },
        { id: 'banco', rotulo: 'Banco de dados' },
        { id: 'primeira', rotulo: 'Primeira abertura' },
      ],
    },
  ];

  /** Seções que ficam dentro de outra página (o quadro "O que está ligado" manda para elas). */
  const DENTRO_DE: Record<string, string> = { backup: 'sistema', atualizacao: 'sistema' };

  const pedida = $derived(pagina ?? rota.consulta.get('secao') ?? 'ligado');
  const atual = $derived(DENTRO_DE[pedida] ?? pedida);
  const hrefDe = (i: Item) => '#' + (i.caminho ?? `/config?secao=${i.id}`);

  // link para uma seção de dentro de uma página (backup): rola até ela depois de desenhar
  $effect(() => {
    const alvo = pedida;
    if (alvo !== atual) tick().then(() => setTimeout(() => document.getElementById(alvo)?.scrollIntoView({ behavior: 'smooth' }), 200));
  });
</script>

<div class="flex min-h-full">
  <aside class="sticky top-0 flex max-h-[calc(100vh-4.25rem)] w-60 shrink-0 flex-col self-start overflow-y-auto border-r border-borda px-3 py-5">
    <h1 class="titulo-pagina mb-3 px-2">Configurações</h1>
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
    </nav>
    <p class="mt-6 px-2 t-legenda text-texto-3">Eng CRM {status.versao} · tudo roda neste computador, sem nuvem.</p>
  </aside>

  <div class="min-w-0 flex-1">
    {#if atual === 'servicos'}
      <Catalogo />
    {:else if atual === 'obrigacoes'}
      <Exigencias />
    {:else}
      <div class="max-w-5xl px-6 py-5">
        {#if atual === 'escritorio'}<ConfigEscritorio />
        {:else if atual === 'agenda'}<ConfigComercial />
        {:else if atual === 'email'}<ConfigEmail />
        {:else if atual === 'mensagens'}<ConfigMensagens />
        {:else if atual === 'validacao'}<ConfigValidacao />
        {:else if atual === 'campanhas'}<ConfigCampanhas />
        {:else if atual === 'receita'}<ConfigReceita />
        {:else if atual === 'bases'}<ConfigBasesPublicas />
        {:else if atual === 'treino'}<ConfigTreino />
        {:else if atual === 'inicio'}<ConfigInicio />
        {:else if atual === 'ia'}<ConfigIa />
        {:else if atual === 'integracao'}<ConfigIntegracao />
        {:else if atual === 'sistema'}<ConfigSistema />
        {:else if atual === 'banco'}<ConfigBanco {status} {onalterado} />
        {:else if atual === 'primeira'}
          <!-- F7-R06: refazer o assistente da primeira abertura -->
          <section class="card" id="primeira">
            <div class="card-titulo">Primeira abertura</div>
            <div class="space-y-3 p-4 t-texto">
              <p class="t-legenda text-texto-2">O assistente pede o escritório, o catálogo, o e-mail e a IA local. Abrir de novo não apaga nada: cada passo mostra o que já existe.</p>
              <button class="btn" onclick={abrirAssistente}>Abrir o assistente</button>
            </div>
          </section>
        {:else}<QuadroLigado />
        {/if}
      </div>
    {/if}
  </div>
</div>
