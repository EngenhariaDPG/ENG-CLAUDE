<script lang="ts">
  // Equipamentos em obra (fase 8 do acabamento, F8-R01 e F8-R03): os equipamentos das locadoras, com a
  // obra onde estão, a próxima inspeção e a situação do prazo nas cores de situação. As abas separam as
  // atrasadas, as que vencem dentro do aviso, as em dia e os fora de obra. A linha abre a ficha.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoEquipamento, TipoEquipamento } from '../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import { criar } from '../criar.svelte';
  import { periodicidade, SITUACAO } from './equipamentos/comum';

  let lista = $state<ResumoEquipamento[] | null>(null);
  let tipos = $state<TipoEquipamento[]>([]);
  let busca = $state('');
  let tipo = $state<number | null>(null);
  let aba = $state('');
  let arquivados = $state(false);

  /** A busca, o tipo e "ver arquivados" vão ao servidor; a aba filtra aqui (para mostrar a contagem). */
  async function carregar() {
    try {
      lista = await chamar('equipamento_listar', { busca, tipo_id: tipo, arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => {
    carregar();
    chamar('equipamento_tipo_listar', {}).then((l) => (tipos = l), tratarErro);
  });

  /** A aba de cada equipamento: a situação do prazo, ou "fora" (fora de obra). */
  const abaDe = (e: ResumoEquipamento) => e.situacao ?? 'fora';
  const ROTULOS: [string, string][] = [['', 'Todos'], ['atrasada', 'Atrasadas'], ['proxima', 'Vencem logo'], ['depois', 'Em dia'], ['fora', 'Fora de obra']];
  const abas = $derived(ROTULOS.map(([id, rotulo]) => ({ id, rotulo, contagem: (lista ?? []).filter((e) => !id || abaDe(e) === id).length })));
  const vistos = $derived((lista ?? []).filter((e) => !aba || abaDe(e) === aba));
</script>

<MoldeLista titulo="Equipamentos" explicacao="Os equipamentos das locadoras nas obras, com a próxima inspeção. A periodicidade conta da liberação inicial; a linha abre a ficha."
  bind:busca dicaBusca="Buscar por equipamento, série, locadora, obra ou construtora" onbuscar={carregar} {abas} bind:aba>
  {#snippet filtros()}
    <select class="input w-56" bind:value={tipo} onchange={carregar} aria-label="Tipo">
      <option value={null}>Todos os tipos</option>
      {#each tipos as t (t.id)}<option value={t.id}>{t.dados.nome}</option>{/each}
    </select>
    <label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivados} onchange={carregar} /> Ver arquivados</label>
  {/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => criar('equipamento')}>Novo equipamento</button>{/snippet}
  {#if !lista}
    <Carregando />
  {:else if !vistos.length}
    <Vazio titulo={busca || tipo || aba ? 'Nada encontrado' : 'Nenhum equipamento ainda'}
      texto={busca || tipo || aba ? '' : 'Cadastre o equipamento da locadora, leve-o a uma obra com a data da liberação inicial e o ERP calcula as inspeções.'}>
      {#snippet acao()}{#if !busca && !tipo && !aba}<button class="btn" onclick={() => criar('equipamento')}>Novo equipamento</button>{/if}{/snippet}
    </Vazio>
  {:else}
    <div class="overflow-x-auto">
      <table class="tabela" data-equipamentos>
        <thead><tr><th>Equipamento</th><th>Tipo</th><th>Locadora</th><th>Obra</th><th>Periodicidade</th><th>Próxima inspeção</th><th>Código</th></tr></thead>
        <tbody>
          {#each vistos as e (e.id)}
            <tr class="clicavel" onclick={() => ir(`/equipamentos/${e.id}`)}>
              <td class="font-medium">{e.identificacao}{#if e.numero_serie}<span class="ml-1 t-legenda font-normal text-texto-3">série {e.numero_serie}</span>{/if}</td>
              <td class="t-legenda">{e.tipo_nome}</td>
              <td class="t-legenda">{e.parceiro_nome}</td>
              <td class="t-legenda">{#if e.obra_nome}{e.obra_nome}{#if e.construtora}<span class="text-texto-3"> · {e.construtora}</span>{/if}{:else}<span class="text-texto-3">fora de obra</span>{/if}</td>
              <td class="t-legenda">{periodicidade(e.periodicidade)}</td>
              <td class="whitespace-nowrap t-legenda">
                {e.proxima ? dataBr(e.proxima) : ''}
                {#if e.situacao}<Badge texto={SITUACAO[e.situacao][0]} tom={SITUACAO[e.situacao][1]} />{/if}
              </td>
              <td class="font-mono t-legenda whitespace-nowrap">{e.codigo}</td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</MoldeLista>
