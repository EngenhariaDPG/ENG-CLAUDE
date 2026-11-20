<script lang="ts">
  // Personas (ADR 0038): para quem as campanhas falam — cargo, empresa, dores, ganhos, objeções e
  // como falar. A IA usa a persona da campanha nas mensagens; o roteiro de ligação, na abertura,
  // nos motivos, nas perguntas e nas objeções. No molde de lista desde a 2.45 [F6-R02]; a busca
  // filtra aqui (a lista é curta).
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { rota } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import type { CanalPersona, Persona } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  const CANAIS: Record<CanalPersona, string> = { whatsapp: 'WhatsApp', email: 'E-mail', ligacao: 'Ligação', visita: 'Visita' };
  type Dados = { nome: string; cargo: string; empresa: string; dores: string; ganhos: string; objecoes: string; como_falar: string; canal_preferido: CanalPersona | '' };
  const VAZIA: Dados = { nome: '', cargo: '', empresa: '', dores: '', ganhos: '', objecoes: '', como_falar: '', canal_preferido: '' };
  const EXEMPLOS: Dados[] = [
    {
      nome: 'Gestor de manutenção da indústria', cargo: 'Gerente ou supervisor de manutenção', empresa: 'Indústria de médio porte (alimentos, laticínios, metalurgia) na região',
      dores: 'Máquina ou caldeira parada no meio da produção\nApontamento na fiscalização (NR-13, NR-12)\nLaudos vencidos espalhados com vários fornecedores',
      ganhos: 'Inspeções e laudos em dia antes da fiscalização\nUm só responsável técnico para chamar\nMenos paradas não programadas',
      objecoes: 'Já tenho quem faça: pergunte quando vence o próximo laudo e ofereça comparar na renovação\nEstá caro: mostre o custo de uma hora de máquina parada',
      como_falar: 'Direto e técnico, sem rodeio. Fala de disponibilidade da máquina, não de "soluções".', canal_preferido: 'whatsapp',
    },
    {
      nome: 'Dono de construtora pequena', cargo: 'Sócio ou engenheiro responsável', empresa: 'Construtora de obras residenciais e comerciais, até 50 funcionários',
      dores: 'Medo de embargo e multa do Ministério do Trabalho\nLinha de vida e içamento sem projeto\nPrazo da obra apertado',
      ganhos: 'Obra sem embargo\nProjeto e ART na mão quando o fiscal pedir\nIçamento seguro sem atrasar o cronograma',
      objecoes: 'A obra é pequena: a NR-35 vale acima de 2 m de altura, qualquer obra\nSó quando o fiscal pedir: a multa e o embargo chegam antes do prazo de regularizar',
      como_falar: 'Prático, fala de prazo e de risco de embargo. Mensagens curtas.', canal_preferido: 'whatsapp',
    },
  ];

  let lista = $state<Persona[] | null>(null);
  let arquivadas = $state(false);
  let busca = $state('');
  const vistos = $derived((lista ?? []).filter((p) => `${p.nome} ${p.cargo ?? ''} ${p.empresa ?? ''}`.toLowerCase().includes(busca.trim().toLowerCase())));
  async function carregar() {
    try {
      lista = await chamar('persona_listar', { incluir_arquivadas: arquivadas });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => {
    carregar();
    if (rota.consulta.get('novo') === '1') abrir(null);
  });
  $effect(() => aoNovo(() => abrir(null)));

  let aberto = $state(false);
  let sel = $state<Persona | null>(null);
  let d = $state<Dados>({ ...VAZIA });
  function abrir(p: Persona | null) {
    sel = p;
    d = p
      ? { nome: p.nome, cargo: p.cargo ?? '', empresa: p.empresa ?? '', dores: p.dores ?? '', ganhos: p.ganhos ?? '', objecoes: p.objecoes ?? '', como_falar: p.como_falar ?? '', canal_preferido: (p.canal_preferido ?? '') as CanalPersona | '' }
      : { ...VAZIA };
    aberto = true;
  }
  const nulo = (s: string) => (s.trim() ? s : null);
  const form = new Formulario(async () => {
    await chamar('persona_salvar', {
      id: sel?.id ?? null,
      dados: {
        nome: d.nome, cargo: nulo(d.cargo), empresa: nulo(d.empresa), dores: nulo(d.dores), ganhos: nulo(d.ganhos),
        objecoes: nulo(d.objecoes), como_falar: nulo(d.como_falar), canal_preferido: d.canal_preferido || null,
      },
    });
    toast.ok('Persona salva');
    aberto = false;
    carregar();
  });
  async function arquivar() {
    if (sel && (await executar('persona_arquivar', { id: sel.id }, 'Persona arquivada'))) {
      aberto = false;
      carregar();
    }
  }
  const linhas = (s: string | null) => (s ?? '').split('\n').map((l) => l.replace(/^[-•*]\s*/, '').trim()).filter(Boolean);
</script>

<MoldeLista titulo="Personas"
  explicacao="Para quem as campanhas falam: cargo, dores, ganhos e objeções; a IA escreve as mensagens para ela. O cartão abre a persona."
  bind:busca dicaBusca="Buscar pelo nome, cargo ou empresa">
  {#snippet filtros()}<label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivadas} onchange={carregar} /> Ver arquivadas</label>{/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => abrir(null)}>Nova persona</button>{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !vistos.length}
      <Vazio titulo="Nenhuma persona" texto="Comece por quem mais compra de você — por exemplo, o gestor de manutenção da indústria ou o dono da construtora. 'Nova persona' traz exemplos para adaptar." />
    {:else}
      <div class="grid gap-3 p-3 md:grid-cols-2 xl:grid-cols-3">
        {#each vistos as p (p.id)}
          <button class="rounded-[3px] border border-borda p-3 text-left hover:border-acento {p.arquivado_em ? 'opacity-60' : ''}" onclick={() => abrir(p)}>
            <div class="flex items-baseline justify-between gap-2">
              <span class="font-medium">{p.nome}</span>
              <span class="shrink-0 t-legenda text-texto-3">{p.campanhas} campanha(s){p.canal_preferido ? ` · ${CANAIS[p.canal_preferido as CanalPersona] ?? ''}` : ''}</span>
            </div>
            {#if p.cargo || p.empresa}<div class="t-legenda text-texto-2">{[p.cargo, p.empresa].filter(Boolean).join(' · ')}</div>{/if}
            <ul class="mt-2 list-disc pl-4 t-legenda text-texto-2">
              {#each linhas(p.dores).slice(0, 3) as l (l)}<li>{l}</li>{/each}
            </ul>
          </button>
        {/each}
      </div>
    {/if}
</MoldeLista>

<FormModal bind:aberto titulo={sel ? 'Editar persona' : 'Nova persona'} {form}>
  {#if !sel}
    <div class="inteiro flex flex-wrap items-center gap-2 t-legenda text-texto-3">
      Começar de um exemplo:
      {#each EXEMPLOS as e (e.nome)}<button type="button" class="btn btn-sm" onclick={() => (d = { ...e })}>{e.nome}</button>{/each}
    </div>
  {/if}
  <Campo rotulo="Nome" obrigatorio erro={form.de('nome', 'Obrigatório')} dica="curto: quem é, em poucas palavras"><input class="input" bind:value={d.nome} /></Campo>
  <Campo rotulo="Cargo" dica="quem decide ou influencia a compra"><input class="input" bind:value={d.cargo} /></Campo>
  <Campo rotulo="Empresa" classe="inteiro" dica="ramo, porte, região"><input class="input" bind:value={d.empresa} /></Campo>
  <Campo rotulo="Dores" obrigatorio classe="inteiro" erro={form.de('dores', 'Escreva ao menos uma dor')} dica="o que pressiona essa pessoa; uma por linha"><textarea class="input" rows="3" bind:value={d.dores}></textarea></Campo>
  <Campo rotulo="O que ganha resolvendo" classe="inteiro" dica="um ganho por linha"><textarea class="input" rows="3" bind:value={d.ganhos}></textarea></Campo>
  <Campo rotulo="Objeções" classe="inteiro" dica={'uma por linha, "objeção: como responder" — vão para o roteiro de ligação'}><textarea class="input" rows="3" bind:value={d.objecoes}></textarea></Campo>
  <Campo rotulo="Como falar com ela" classe="inteiro" dica="tom, palavras que ela usa, o que evitar"><textarea class="input" rows="2" bind:value={d.como_falar}></textarea></Campo>
  <Campo rotulo="Canal em que costuma responder">
    <select class="input" bind:value={d.canal_preferido}><option value="">—</option>{#each Object.entries(CANAIS) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
  </Campo>
  {#snippet acoes()}
    {#if sel && !sel.arquivado_em}<button class="btn btn-perigo mr-auto" onclick={arquivar}>Arquivar</button>{/if}
  {/snippet}
</FormModal>
