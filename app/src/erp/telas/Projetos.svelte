<script lang="ts">
  // Projetos (1.2): o trabalho de cada cliente, com a situação, o % feito pelo cronograma, o fim
  // previsto e a entrega combinada. Os em andamento e com entrega mais perto ficam no alto; o
  // atrasado tem o aviso. Clicar abre o projeto com tudo dentro.
  import { untrack } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoProjeto } from '../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import NovoProjeto from '../ui/NovoProjeto.svelte';
  import { STATUS } from './projetos/comum';

  let lista = $state<ResumoProjeto[] | null>(null);
  let busca = $state('');
  let aba = $state('abertos');
  let novo = $state(false);
  let espera: ReturnType<typeof setTimeout> | undefined;

  async function carregar() {
    try {
      const status = ['planejado', 'em_andamento', 'pausado', 'concluido', 'cancelado'].includes(aba) ? aba : null;
      const l = await chamar('projeto_listar', { busca, status, arquivados: aba === 'arquivados' });
      // "Abertos" = planejados, em andamento e pausados
      lista = aba === 'abertos' ? l.filter((p) => ['planejado', 'em_andamento', 'pausado'].includes(p.status)) : l;
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    void aba;
    untrack(carregar);
  });
  const abas = [
    { id: 'abertos', rotulo: 'Abertos' }, { id: 'em_andamento', rotulo: 'Em andamento' }, { id: 'planejado', rotulo: 'Planejados' },
    { id: 'pausado', rotulo: 'Pausados' }, { id: 'concluido', rotulo: 'Concluídos' }, { id: 'todos', rotulo: 'Todos' },
    { id: 'arquivados', rotulo: 'Arquivados' },
  ];
</script>

<div class="w-full space-y-3 px-6 py-5">
  <div class="flex flex-wrap items-center gap-3">
    <h1 class="text-lg font-semibold">Projetos</h1>
    <div class="ml-auto flex flex-wrap items-center gap-2">
      <input class="input w-96" placeholder="Buscar por título, código, cliente ou local" bind:value={busca}
        oninput={() => { clearTimeout(espera); espera = setTimeout(carregar, 300); }} />
      <button class="btn btn-primario" onclick={() => (novo = true)}>Novo projeto</button>
    </div>
  </div>
  <Abas {abas} bind:atual={aba} />
  <section class="card">
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      <Vazio titulo={busca || aba !== 'abertos' ? 'Nada encontrado' : 'Nenhum projeto aberto'}
        texto={busca || aba !== 'abertos' ? '' : 'O projeto junta o trabalho de um cliente: o cronograma, os orçamentos, o contrato, as OS, os documentos e o financeiro.'}>
        {#snippet acao()}{#if !busca && aba === 'abertos'}<button class="btn btn-primario" onclick={() => (novo = true)}>Novo projeto</button>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Código</th><th>Projeto</th><th>Cliente</th><th>Situação</th><th class="w-40">Feito</th><th>Fim previsto</th><th>Entrega combinada</th></tr></thead>
          <tbody>
            {#each lista as p (p.id)}
              <tr class="clicavel" onclick={() => ir(`/projetos/${p.id}`)}>
                <td class="font-mono text-[12px] whitespace-nowrap">{p.codigo}</td>
                <td class="font-medium">{p.dados.titulo}{#if p.dados.responsavel}<div class="text-[11px] font-normal text-texto-3">{p.dados.responsavel}</div>{/if}</td>
                <td class="text-[12px]">{p.parceiro_nome}</td>
                <td><Badge texto={STATUS[p.status][0]} tom={STATUS[p.status][1]} /></td>
                <td>
                  <div class="flex items-center gap-2">
                    <div class="h-1.5 flex-1 rounded-full bg-superficie-2"><div class="h-1.5 rounded-full bg-acento" style="width: {p.percentual}%"></div></div>
                    <span class="num text-[12px]">{p.percentual}%</span>
                  </div>
                  {#if p.etapas_atrasadas}<div class="text-[11px] text-perigo">{p.etapas_atrasadas} etapa(s) atrasada(s)</div>{/if}
                </td>
                <td class="text-[12px] whitespace-nowrap">{p.fim ? dataBr(p.fim) : '—'}</td>
                <td class="text-[12px] whitespace-nowrap">{p.entregue_em ? `entregue ${dataBr(p.entregue_em)}` : p.dados.entrega_prevista ? dataBr(p.dados.entrega_prevista) : '—'}
                  {#if p.atrasado}<Badge texto="atrasado" tom="vermelho" />{/if}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
  </section>
</div>

<NovoProjeto bind:aberto={novo} />
