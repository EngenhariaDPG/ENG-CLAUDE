<script lang="ts">
  // Parceiros (ADR 0033): quem indica clientes, com as indicações, as vendas e a comissão de cada um.
  // No molde de lista desde a 2.45 [F6-R02]; a busca filtra aqui (a lista é curta).
  import { onMount } from 'svelte';
  import { abrirLink, chamar, executar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { rota } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import { codificarUrl, data, inteiro, moeda, paraDecimal, telefone } from '$lib/formato';
  import type { Parceiro, TipoParceiro } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Kpi from '$lib/ui/Kpi.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  const TIPOS: Record<TipoParceiro, string> = {
    instalador: 'Instalador (ar-condicionado, elétrica…)', locadora: 'Locadora de equipamentos', contador: 'Contador', tecnico_seguranca: 'Técnico de segurança',
    arquiteto: 'Arquiteto ou engenheiro', construtora: 'Construtora', cliente: 'Cliente que indica', sebrae: 'Sebrae / associação', outro: 'Outro',
  };

  let lista = $state<Parceiro[] | null>(null);
  let arquivados = $state(false);
  let busca = $state('');
  const vistos = $derived((lista ?? []).filter((p) => `${p.nome} ${p.contato ?? ''} ${p.cidade ?? ''}`.toLowerCase().includes(busca.trim().toLowerCase())));
  async function carregar() {
    try {
      lista = await chamar('parceiro_listar', { incluir_arquivados: arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => {
    carregar();
    if (rota.consulta.get('novo') === '1') abrir(null);
  });
  $effect(() => aoNovo(() => abrir(null)));

  const comissao = (p: Parceiro) => (p.comissao_pct ? (Number(p.valor_ganho) * Number(p.comissao_pct)) / 100 : 0);
  const tot = $derived((lista ?? []).reduce((a, p) => ({ i: a.i + p.indicacoes, g: a.g + p.ganhas, v: a.v + Number(p.valor_ganho), c: a.c + comissao(p) }), { i: 0, g: 0, v: 0, c: 0 }));

  let aberto = $state(false);
  let sel = $state<Parceiro | null>(null);
  let d = $state({ nome: '', tipo: 'instalador' as TipoParceiro, contato: '', telefone: '', email: '', cidade: '', comissao_pct: '', obs: '' });
  function abrir(p: Parceiro | null) {
    sel = p;
    d = p
      ? { nome: p.nome, tipo: p.tipo, contato: p.contato ?? '', telefone: p.telefone ?? '', email: p.email ?? '', cidade: p.cidade ?? '', comissao_pct: p.comissao_pct ?? '', obs: p.obs ?? '' }
      : { nome: '', tipo: 'instalador', contato: '', telefone: '', email: '', cidade: '', comissao_pct: '', obs: '' };
    aberto = true;
  }
  const form = new Formulario(async () => {
    await chamar('parceiro_salvar', {
      id: sel?.id ?? null,
      dados: { ...d, contato: d.contato || null, telefone: d.telefone || null, email: d.email || null, cidade: d.cidade || null, obs: d.obs || null, comissao_pct: paraDecimal(d.comissao_pct) },
    });
    toast.ok('Parceiro salvo');
    aberto = false;
    carregar();
  });
  async function arquivar() {
    if (sel && (await executar('parceiro_arquivar', { id: sel.id }, 'Parceiro arquivado'))) {
      aberto = false;
      carregar();
    }
  }
  function whatsapp(p: Parceiro) {
    if (!p.telefone) return;
    const nome = (p.contato ?? p.nome).split(' ')[0];
    abrirLink(`https://wa.me/55${p.telefone}?text=${codificarUrl(`Olá ${nome}, tudo bem? Passando para lembrar que seguimos à disposição para os seus clientes (laudos, PMOC, NR-13, linha de vida). Indicou, a gente cuida bem!`)}`);
  }
</script>

<MoldeLista titulo="Parceiros"
  explicacao="Quem indica clientes, com as indicações, as vendas e a comissão; escolha o parceiro na oportunidade de origem “Indicação”. A linha abre o parceiro."
  bind:busca dicaBusca="Buscar pelo nome, contato ou cidade">
  {#snippet numeros()}
    {#if lista}
      <div class="grid grid-cols-2 gap-3 md:grid-cols-4">
        <Kpi rotulo="Parceiros" valor={inteiro(lista.filter((p) => !p.arquivado_em).length)} />
        <Kpi rotulo="Indicações" valor={inteiro(tot.i)} />
        <Kpi rotulo="Vendas por indicação" valor={inteiro(tot.g)} detalhe={moeda(tot.v)} tom={tot.g ? 'ok' : 'normal'} />
        <Kpi rotulo="Comissões" valor={moeda(tot.c)} detalhe="pelo % combinado de cada um" />
      </div>
    {/if}
  {/snippet}
  {#snippet filtros()}<label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivados} onchange={carregar} /> Ver arquivados</label>{/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => abrir(null)}>Novo parceiro</button>{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !vistos.length}
      <Vazio titulo="Nenhum parceiro" texto="Cadastre quem já te indicou cliente — a comunidade de instaladores, a locadora, o contador." />
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Parceiro</th><th>Tipo</th><th>Contato</th><th class="num">Indicações</th><th class="num">Abertas</th><th class="num">Vendas</th><th class="num">Vendido</th><th class="num">Comissão</th><th>Última</th><th></th></tr></thead>
          <tbody>
            {#each vistos as p (p.id)}
              <tr class="clicavel {p.arquivado_em ? 'opacity-60' : ''}" onclick={() => abrir(p)}>
                <td class="font-medium">{p.nome}{#if p.cidade}<div class="t-legenda font-normal text-texto-3">{p.cidade}</div>{/if}</td>
                <td class="t-legenda">{TIPOS[p.tipo] ?? p.tipo}</td>
                <td class="t-legenda">{p.contato ?? ''}{p.telefone ? ` · ${telefone(p.telefone)}` : ''}</td>
                <td class="num">{inteiro(p.indicacoes)}</td>
                <td class="num">{inteiro(p.abertas)}</td>
                <td class="num">{inteiro(p.ganhas)}</td>
                <td class="num">{moeda(p.valor_ganho)}</td>
                <td class="num">{p.comissao_pct ? moeda(comissao(p)) : '—'}</td>
                <td class="t-legenda">{p.ultima_indicacao ? data(p.ultima_indicacao) : '—'}</td>
                <td class="text-right" onclick={(e) => e.stopPropagation()}>
                  {#if p.telefone && p.telefone.length === 11}<button class="btn btn-sm" onclick={() => whatsapp(p)}>WhatsApp</button>{/if}
                </td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
    {/if}
</MoldeLista>

<FormModal bind:aberto titulo={sel ? 'Editar parceiro' : 'Novo parceiro'} {form}>
  <Campo rotulo="Nome" obrigatorio erro={form.de('nome', 'Obrigatório')}><input class="input" bind:value={d.nome} /></Campo>
  <Campo rotulo="Tipo" obrigatorio>
    <select class="input" bind:value={d.tipo}>{#each Object.entries(TIPOS) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
  </Campo>
  <Campo rotulo="Pessoa de contato"><input class="input" bind:value={d.contato} /></Campo>
  <Campo rotulo="Telefone / WhatsApp" erro={form.de('telefone', 'Com DDD')}><input class="input" bind:value={d.telefone} /></Campo>
  <Campo rotulo="E-mail" erro={form.de('email', 'E-mail inválido')}><input class="input" bind:value={d.email} /></Campo>
  <Campo rotulo="Cidade"><input class="input" bind:value={d.cidade} /></Campo>
  <Campo rotulo="Comissão (% do vendido)" erro={form.de('comissao_pct', 'De 0 a 50%')} dica="vazio = sem comissão"><input class="input" bind:value={d.comissao_pct} /></Campo>
  <Campo rotulo="Observações" classe="inteiro"><textarea class="input" rows="2" bind:value={d.obs}></textarea></Campo>
  {#snippet acoes()}
    {#if sel && !sel.arquivado_em}<button class="btn btn-perigo mr-auto" onclick={arquivar}>Arquivar</button>{/if}
  {/snippet}
</FormModal>
