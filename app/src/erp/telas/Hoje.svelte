<script lang="ts">
  // Hoje (ERP 1.4, ADR 0049), no lugar do antigo Início: abre no que precisa de você — uma lista só,
  // o mais urgente no alto, cada linha com o botão da tela que resolve —, os projetos fixados e os
  // recentes, e o mês em três números (cada um abre a lista dele). Os primeiros passos só aparecem
  // enquanto falta algo do essencial (empresa, custo da hora, catálogo, clientes).
  import PopupGestao from '../ui/PopupGestao.svelte';
  import NovoProjeto from '../ui/NovoProjeto.svelte';
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import { carregarHoje, pendencias, type DadosHoje, type Pendencia } from '../hoje';
  import { fixados, recentes, type ProjetoLembrado } from '../recentes';
  import { moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Kpi from '$lib/ui/Kpi.svelte';
  import Icone from '../ui/Icone.svelte';

  let d = $state<DadosHoje | null>(null);
  let lista = $state<Pendencia[]>([]);
  let novoProjeto = $state(false);
  /** O que falta do essencial: [título, o que fazer, caminho]. */
  let faltam = $state<[string, string, string][]>([]);
  const fix: ProjetoLembrado[] = fixados();
  const rec: ProjetoLembrado[] = recentes().filter((r) => !fix.some((f) => f.id === r.id));

  onMount(async () => {
    try {
      d = await carregarHoje();
      lista = pendencias(d);
      const [empresa, horas, servicos, clientes] = await Promise.all([
        chamar('empresa_ver'),
        chamar('custo_hora_listar'),
        chamar('servico_listar'),
        chamar('parceiro_listar', { papel: 'cliente' }),
      ]);
      faltam = [
        !empresa?.razao_social && ['Dados da empresa', 'Razão social, CNPJ, CREA e o regime: saem nos orçamentos.', '/empresa'],
        !horas.length && ['Custo da hora', 'Quanto o mês custa ÷ as horas que você vende.', '/custo-hora'],
        !servicos.length && ['Catálogo de serviços', 'Os serviços que você vende, com modelos prontos.', '/catalogo'],
        !clientes.length && ['Clientes', 'Com o CNPJ, o ERP busca os dados na Receita.', '/clientes/novo'],
      ].filter(Boolean) as [string, string, string][];
    } catch (e) {
      tratarErro(e);
    }
  });

  const COR = { perigo: 'bg-perigo', alerta: 'bg-alerta', normal: 'bg-texto-3' } as const;
  const hoje = new Date().toLocaleDateString('pt-BR', { weekday: 'long', day: 'numeric', month: 'long' });
</script>

<!-- o Eng Gestão antigo: pergunta uma vez só, com a integração ligada e nada importado (1.0) -->
<PopupGestao />
<div class="w-full space-y-4 px-6 py-5">
  <div class="flex flex-wrap items-end justify-between gap-3">
    <div>
      <h1 class="text-lg font-semibold">Hoje</h1>
      <p class="text-[12px] text-texto-3 first-letter:uppercase">{hoje}</p>
    </div>
    <div class="flex gap-2">
      <a class="btn" href="#/orcamentos/novo">Novo orçamento</a>
      <button class="btn btn-primario" onclick={() => (novoProjeto = true)}>Novo projeto</button>
    </div>
  </div>

  {#if faltam.length}
    <section class="card">
      <div class="card-titulo">Para começar <span class="font-normal text-texto-3">falta{faltam.length === 1 ? '' : 'm'} {faltam.length}</span></div>
      <div class="divide-y divide-borda">
        {#each faltam as [titulo, texto, caminho] (titulo)}
          <a class="flex items-center gap-3 px-4 py-2.5 hover:bg-superficie-2" href={'#' + caminho}>
            <span class="text-alerta"><Icone nome="alerta" tamanho={14} /></span>
            <span class="text-[13px] font-medium">{titulo}</span>
            <span class="truncate text-[12px] text-texto-2">{texto}</span>
          </a>
        {/each}
      </div>
    </section>
  {/if}

  {#if !d}
    <Carregando />
  {:else}
    <div class="grid gap-4 lg:grid-cols-[1fr_340px]">
      <section class="card self-start">
        <div class="card-titulo">Precisa de você <span class="font-normal text-texto-3">{lista.length}</span></div>
        <div class="divide-y divide-borda">
          {#each lista as p (p.chave)}
            <div class="flex items-center gap-3 px-4 py-2.5">
              <span class="h-2 w-2 shrink-0 rounded-full {COR[p.gravidade]}" title={p.gravidade}></span>
              <div class="min-w-0 flex-1">
                <div class="truncate text-[13px] font-medium">{p.titulo}</div>
                <div class="truncate text-[12px] text-texto-3">{p.detalhe}</div>
              </div>
              <a class="btn btn-sm shrink-0" href={'#' + p.caminho}>{p.acao}</a>
            </div>
          {:else}
            <p class="px-4 py-8 text-center text-[13px] text-texto-3">Nada pendente. Bom trabalho.</p>
          {/each}
        </div>
      </section>

      <div class="space-y-4">
        {#if fix.length}
          <section class="card">
            <div class="card-titulo">Fixados</div>
            {#each fix as p (p.id)}
              <a class="block px-4 py-2 hover:bg-superficie-2" href="#/projetos/{p.id}">
                <div class="truncate text-[13px] font-medium">★ {p.titulo}</div>
                <div class="truncate text-[11px] text-texto-3">{p.codigo} · {p.cliente}</div>
              </a>
            {/each}
          </section>
        {/if}
        {#if rec.length || !fix.length}
          <section class="card">
            <div class="card-titulo">Recentes <a class="link text-xs font-normal" href="#/projetos">todos os projetos</a></div>
            {#each rec as p (p.id)}
              <a class="block px-4 py-2 hover:bg-superficie-2" href="#/projetos/{p.id}">
                <div class="truncate text-[13px] font-medium">{p.titulo}</div>
                <div class="truncate text-[11px] text-texto-3">{p.codigo} · {p.cliente}</div>
              </a>
            {:else}
              <p class="px-4 py-4 text-[12px] text-texto-3">Os projetos que você abrir aparecem aqui. A estrela (☆) no projeto fixa ele no alto.</p>
            {/each}
          </section>
        {/if}
        <div class="grid grid-cols-1 gap-3">
          <Kpi rotulo="Projetos em andamento" valor={String(d.projetos.em_andamento)} detalhe={d.projetos.atrasados.length ? `${d.projetos.atrasados.length} atrasado(s)` : 'nenhum atrasado'} tom={d.projetos.atrasados.length ? 'alerta' : 'normal'} onclick={() => ir('/projetos')} />
          <Kpi rotulo="A receber em 30 dias" valor={moeda(d.contratos.proximas_valor)} detalhe={`${d.contratos.proximas} ${d.contratos.proximas === 1 ? 'parcela' : 'parcelas'} dos contratos`} onclick={() => ir(d?.financeiro ? '/financeiro' : '/contratos')} />
          <Kpi rotulo="Ordens de serviço em 7 dias" valor={String(d.os.proximos_7)} detalhe={`${d.os.hoje} hoje`} onclick={() => ir('/os')} />
        </div>
      </div>
    </div>
  {/if}
</div>

<NovoProjeto bind:aberto={novoProjeto} />
