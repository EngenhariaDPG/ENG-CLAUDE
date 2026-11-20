<script lang="ts">
  // Projetos (1.2): o trabalho de cada cliente, com a situação, o % feito pelo cronograma, o fim
  // previsto e a entrega combinada. Os em andamento e com entrega mais perto ficam no alto; o
  // atrasado tem o aviso. Clicar abre o projeto com tudo dentro.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoProjeto } from '../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import NovoProjeto from '../ui/NovoProjeto.svelte';
  import { STATUS } from './projetos/comum';

  let lista = $state<ResumoProjeto[] | null>(null);
  let busca = $state('');
  let aba = $state('abertos');
  let arquivados = $state(false);
  let novo = $state(false);

  /** Carrega todos (a busca e "ver arquivados" vão ao servidor); as abas filtram aqui, para as contagens. */
  async function carregar() {
    try {
      lista = await chamar('projeto_listar', { busca, status: null, arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  /** "Abertos" = planejados, em andamento e pausados. */
  const naAba = (p: ResumoProjeto, aba: string) =>
    aba === 'todos' || (aba === 'abertos' ? ['planejado', 'em_andamento', 'pausado'].includes(p.status) : p.status === aba);
  const ROTULOS: [string, string][] = [['abertos', 'Abertos'], ['em_andamento', 'Em andamento'], ['planejado', 'Planejados'], ['pausado', 'Pausados'], ['concluido', 'Concluídos'], ['todos', 'Todos']];
  const abas = $derived(ROTULOS.map(([id, rotulo]) => ({ id, rotulo, contagem: (lista ?? []).filter((p) => naAba(p, id)).length })));
  const vistos = $derived((lista ?? []).filter((p) => naAba(p, aba)));
</script>

<MoldeLista titulo="Projetos" explicacao="O trabalho de cada cliente, com o % feito pelo cronograma e a entrega combinada. A linha abre o projeto."
  bind:busca dicaBusca="Buscar por título, código, cliente ou local" onbuscar={carregar} {abas} bind:aba>
  {#snippet filtros()}<label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivados} onchange={carregar} /> Ver arquivados</label>{/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => (novo = true)}>Novo projeto</button>{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !vistos.length}
      <Vazio titulo={busca || aba !== 'abertos' ? 'Nada encontrado' : 'Nenhum projeto aberto'}
        texto={busca || aba !== 'abertos' ? '' : 'O projeto junta o trabalho de um cliente: o cronograma, os orçamentos, o contrato, as OS, os documentos e o financeiro.'}>
        {#snippet acao()}{#if !busca && aba === 'abertos'}<button class="btn" onclick={() => (novo = true)}>Novo projeto</button>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Código</th><th>Projeto</th><th>Cliente</th><th>Situação</th><th class="w-40">Feito</th><th>Fim previsto</th><th>Entrega combinada</th></tr></thead>
          <tbody>
            {#each vistos as p (p.id)}
              <tr class="clicavel" onclick={() => ir(`/projetos/${p.id}`)}>
                <td class="font-mono t-legenda whitespace-nowrap">{p.codigo}</td>
                <td class="font-medium">{p.dados.titulo}{#if p.dados.responsavel}<div class="t-legenda font-normal text-texto-3">{p.dados.responsavel}</div>{/if}</td>
                <td class="t-legenda">{p.parceiro_nome}</td>
                <td><Badge texto={STATUS[p.status][0]} tom={STATUS[p.status][1]} /></td>
                <td>
                  <div class="flex items-center gap-2">
                    <div class="h-1.5 flex-1 rounded-full bg-superficie-2"><div class="h-1.5 rounded-full bg-acento" style="width: {p.percentual}%"></div></div>
                    <span class="num t-legenda">{p.percentual}%</span>
                  </div>
                  {#if p.etapas_atrasadas}<div class="t-legenda text-perigo">{p.etapas_atrasadas} etapa(s) atrasada(s)</div>{/if}
                </td>
                <td class="t-legenda whitespace-nowrap">{p.fim ? dataBr(p.fim) : '—'}</td>
                <td class="t-legenda whitespace-nowrap">{p.entregue_em ? `entregue ${dataBr(p.entregue_em)}` : p.dados.entrega_prevista ? dataBr(p.dados.entrega_prevista) : '—'}
                  {#if p.atrasado}<Badge texto="atrasado" tom="vermelho" />{/if}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
</MoldeLista>

<NovoProjeto bind:aberto={novo} />
