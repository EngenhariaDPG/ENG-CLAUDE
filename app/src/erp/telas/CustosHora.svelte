<script lang="ts">
  // Custo da hora: o seu (custo do mês ÷ horas que você vende) e o de quem você contrata. O padrão
  // entra sozinho nas horas dos serviços novos. A conta de verdade é a do servidor
  // (`custo_hora::conferir`); a prévia aqui é só para você ver enquanto digita.
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { CustoHora, DadosCustoHora } from '../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { moeda, paraDecimal } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import CampoValor from '$lib/ui/CampoValor.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';

  let lista = $state<CustoHora[] | null>(null);
  let arquivados = $state(false);
  let busca = $state('');
  let aberto = $state(false);
  let editando = $state<number | null>(null);
  let d = $state<DadosCustoHora>(novo());

  function novo(): DadosCustoHora {
    return { nome: '', tipo: 'proprio', custo_mensal: null, horas_mes: null, valor_hora: null, padrao: false, observacao: null };
  }
  async function carregar() {
    try {
      lista = await chamar('custo_hora_listar', { arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  function abrir(c?: CustoHora) {
    editando = c?.id ?? null;
    d = c ? $state.snapshot(c.dados) : novo();
    form.limpar();
    aberto = true;
  }
  const form = new Formulario(async () => {
    await chamar('custo_hora_salvar', { id: editando, dados: { ...d, horas_mes: paraDecimal(String(d.horas_mes ?? '')) } });
    toast.ok('Custo da hora salvo');
    aberto = false;
    carregar();
  });
  async function arquivar(c: CustoHora) {
    if (await executar('custo_hora_arquivar', { id: c.id, arquivar: !c.arquivado_em }, c.arquivado_em ? 'Reativado' : 'Arquivado')) carregar();
  }
  /** A busca filtra aqui pelo nome (a lista é curta). */
  const vistos = $derived((lista ?? []).filter((c) => c.dados.nome.toLowerCase().includes(busca.trim().toLowerCase())));
  /** a prévia da hora própria: custo do mês ÷ horas */
  const previa = $derived.by(() => {
    const c = Number(d.custo_mensal);
    const h = Number(paraDecimal(String(d.horas_mes ?? '')));
    return d.tipo === 'proprio' && c > 0 && h > 0 ? c / h : null;
  });
</script>

<MoldeLista titulo="Custo da hora" explicacao="O que custa uma hora sua ou de quem você contrata; o padrão entra nas horas dos serviços novos. A linha abre a conta."
  bind:busca dicaBusca="Buscar pelo nome">
  {#snippet filtros()}<label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivados} onchange={carregar} /> Ver arquivados</label>{/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => abrir()}>Novo</button>{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !vistos.length}
      <Vazio titulo={busca ? 'Nada encontrado' : 'Nenhum custo da hora'} texto="Comece pelo seu: quanto o mês custa e quantas horas você vende.">
        {#snippet acao()}<button class="btn" onclick={() => abrir()}>Calcular o meu</button>{/snippet}
      </Vazio>
    {:else}
      <table class="tabela">
        <thead><tr><th>Nome</th><th>De quem</th><th class="text-right">Conta</th><th class="text-right">Valor da hora</th><th></th></tr></thead>
        <tbody>
          {#each vistos as c (c.id)}
            <tr class="clicavel" onclick={() => abrir(c)}>
              <td class="font-medium">{c.dados.nome} {#if c.dados.padrao}<Badge texto="padrão" tom="verde" />{/if}{#if c.arquivado_em}<Badge texto="arquivado" />{/if}</td>
              <td>{c.dados.tipo === 'proprio' ? 'Própria' : 'Terceiro'}</td>
              <td class="num text-right t-legenda text-texto-3">{c.dados.tipo === 'proprio' ? `${moeda(c.dados.custo_mensal)} ÷ ${c.dados.horas_mes} h` : ''}</td>
              <td class="num text-right font-medium">{moeda(c.valor_hora)}</td>
              <td class="text-right"><button class="btn btn-fantasma btn-sm" onclick={(e) => { e.stopPropagation(); arquivar(c); }}>{c.arquivado_em ? 'Reativar' : 'Arquivar'}</button></td>
            </tr>
          {/each}
        </tbody>
      </table>
    {/if}
</MoldeLista>

<FormModal bind:aberto titulo={editando ? 'Custo da hora' : 'Novo custo da hora'} {form}>
  <p class="inteiro t-texto text-texto-2">
    O seu custo da hora é o que o mês custa (pró-labore, aluguel, carro, contador, programas, encargos) dividido pelas horas que você
    consegue <b>vender</b> no mês — deslocamento, administração e proposta não entram. É a base do custo dos serviços e dos orçamentos.
  </p>
  <Campo rotulo="Nome" obrigatorio erro={form.de('nome', 'Dê um nome')} classe="inteiro"><input class="input" bind:value={d.nome} placeholder="Engenheiro — eu" /></Campo>
  <Campo rotulo="De quem é a hora" classe="inteiro">
    <div class="flex gap-4 pt-1.5">
      <label class="flex items-center gap-2"><input type="radio" bind:group={d.tipo} value="proprio" /> Minha (calcular)</label>
      <label class="flex items-center gap-2"><input type="radio" bind:group={d.tipo} value="terceiro" /> De terceiro (valor que ele cobra)</label>
    </div>
  </Campo>
  {#if d.tipo === 'proprio'}
    <Campo rotulo="Quanto o mês custa" erro={form.de('custo_mensal', 'Maior que zero')} dica="Pró-labore + despesas fixas + encargos"><CampoValor bind:valor={d.custo_mensal} /></Campo>
    <Campo rotulo="Horas vendidas no mês" erro={form.de('horas_mes', 'De 1 a 744')} dica="Ex.: 110 (não as horas trabalhadas)"><input class="input" inputmode="decimal" bind:value={d.horas_mes} /></Campo>
    <div class="inteiro rounded-[2px] bg-superficie-2 px-3 py-2 t-texto">Valor da hora: <b class="num">{previa === null ? '—' : moeda(previa)}</b></div>
  {:else}
    <Campo rotulo="Valor da hora" erro={form.de('valor_hora', 'Informe o valor')}><CampoValor bind:valor={d.valor_hora} /></Campo>
  {/if}
  <label class="inteiro flex items-center gap-2 t-texto"><input type="checkbox" bind:checked={d.padrao} /> Padrão (entra sozinho nas horas dos serviços novos)</label>
  <Campo rotulo="Observação" classe="inteiro"><textarea class="input" rows="2" bind:value={d.observacao}></textarea></Campo>
</FormModal>
