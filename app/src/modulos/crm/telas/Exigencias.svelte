<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { rota } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import type { ExigenciaCnae, Servico } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  let lista = $state<ExigenciaCnae[] | null>(null);
  let servicos = $state<Servico[]>([]);
  let temas = $state<{ codigo: string; rotulo: string; norma: string; servicos_reserva: string[] }[]>([]);
  let filtro = $state('');
  let aberto = $state(false);
  let sel = $state<ExigenciaCnae | null>(null);
  // 2.44 (F5-R03): a obrigação pode apontar para um serviço do catálogo do Eng ERP pelo código lá
  let d = $state({ cnae_prefixo: '', tema: '', exigencia: '', norma: '', servico_codigo_erp: '' });
  /** Os serviços do Eng ERP (a cópia no CRM, com o código de lá). */
  const doErp = $derived((servicos ?? []).filter((s) => s.codigo_erp && !s.arquivado_em));

  async function carregar() {
    try {
      [lista, servicos, temas] = await Promise.all([chamar('exigencia_listar'), chamar('servico_listar'), chamar('raio_x_temas')]);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => {
    carregar();
    if (rota.consulta.get('novo') === '1') abrir(null);
  });
  $effect(() => aoNovo(() => abrir(null)));

  function abrir(x: ExigenciaCnae | null) {
    sel = x;
    d = x
      ? { cnae_prefixo: x.cnae_prefixo, tema: x.tema, exigencia: x.exigencia, norma: x.norma ?? '', servico_codigo_erp: x.servico_codigo_erp ?? '' }
      : { cnae_prefixo: '', tema: '', exigencia: '', norma: '', servico_codigo_erp: '' };
    aberto = true;
  }
  const form = new Formulario(async () => {
    await chamar('exigencia_salvar', { id: sel?.id ?? null, dados: { ...d, norma: d.norma || null, servico_codigo_erp: d.servico_codigo_erp || null } });
    toast.ok('Regra salva');
    aberto = false;
    carregar();
  });
  async function arquivar() {
    if (sel && (await executar('exigencia_arquivar', { id: sel.id }, 'Regra arquivada'))) {
      aberto = false;
      carregar();
    }
  }

  const rotulo = (c: string) => temas.find((t) => t.codigo === c)?.rotulo ?? c;
  // como o Raio-X decide (`atende`): pelas necessidades marcadas no serviço; serviço sem nenhuma marcada vale pelo nome
  const chave = (s: string) => s.normalize('NFD').replace(/[\u0300-\u036f]/g, '').toLowerCase().split(/[^a-z0-9]+/).filter(Boolean).join(' ');
  function servicosDo(tema: string): Servico[] {
    const reserva = (temas.find((t) => t.codigo === tema)?.servicos_reserva ?? []).map(chave);
    return servicos.filter((s) => (s.temas.length ? s.temas.includes(tema) : reserva.includes(chave(s.nome))));
  }
  // o começo do CNAE no formato da Receita, até onde tem dígitos ("4322302" → "4322-3/02", "43" → "43")
  function cnae(p: string): string {
    if (p.length <= 4) return p;
    return p.slice(0, 4) + '-' + p.slice(4, 5) + (p.length > 5 ? '/' + p.slice(5) : '');
  }
  const visiveis = $derived.by(() => {
    const f = filtro.trim().toLowerCase();
    if (!lista) return [];
    if (!f) return lista;
    return lista.filter((x) => x.cnae_prefixo.startsWith(f.replace(/\D/g, '') || '§') || x.exigencia.toLowerCase().includes(f)
      || (x.norma ?? '').toLowerCase().includes(f) || rotulo(x.tema).toLowerCase().includes(f));
  });
  const semServico = $derived(new Set((lista ?? []).map((x) => x.tema).filter((t) => !servicosDo(t).length)));
</script>

<div class="w-full px-6 py-5">
  <div class="mb-4 flex items-start justify-between gap-4">
    <div>
      <h1 class="titulo-pagina">Tabela de obrigações</h1>
      <p class="sub">O que cada atividade (CNAE) obriga a empresa a ter. O Raio-X aplica estas regras ao CNAE principal e aos secundários, junta o grau de risco da NR-4 e indica os serviços do <a class="link" href="#/config/servicos">catálogo</a> que atendem cada necessidade.</p>
    </div>
    <button class="btn btn-primario shrink-0" onclick={() => abrir(null)}>Nova regra</button>
  </div>
  {#if !lista}
    <Carregando />
  {:else}
    {#if semServico.size}
      <div class="mb-3 rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-[13px] text-alerta">
        Nenhum serviço do catálogo atende: {[...semServico].map(rotulo).join(', ')}. O Raio-X mostra a necessidade, mas não indica serviço — marque a necessidade num serviço do <a class="link" href="#/config/servicos">catálogo</a>, ou é um serviço que falta oferecer.
      </div>
    {/if}
    <input class="input mb-3 w-80" bind:value={filtro} placeholder="Filtrar por CNAE, norma ou palavra" />
    <div class="card overflow-x-auto">
      <table class="tabela w-full text-[13px]">
        <thead>
          <tr><th class="w-28 text-left">CNAE começa com</th><th class="text-left">Necessidade</th><th class="text-left">Exigência</th><th class="text-left">Norma</th><th class="text-left">Serviços que atendem</th></tr>
        </thead>
        <tbody>
          {#each visiveis as x (x.id)}
            <tr class="cursor-pointer hover:bg-superficie-2" onclick={() => abrir(x)}>
              <td class="font-mono">{cnae(x.cnae_prefixo)}</td>
              <td>{rotulo(x.tema)}</td>
              <td class="text-texto-2">{x.exigencia}</td>
              <td class="whitespace-nowrap">{x.norma ?? ''}</td>
              <td>
                {#if x.servico_codigo_erp}<span class="font-mono text-[11px] text-texto-3">{x.servico_codigo_erp}</span> {doErp.find((s) => s.codigo_erp === x.servico_codigo_erp)?.nome ?? ''}
                {:else if servicosDo(x.tema).length}{servicosDo(x.tema).map((s) => s.nome).join(', ')}{:else}<span class="text-alerta">nenhum</span>{/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
      {#if !visiveis.length}<div class="p-4 text-texto-3">Nenhuma regra{filtro ? ' com esse filtro' : ''}.</div>{/if}
    </div>
  {/if}
</div>

<FormModal bind:aberto titulo={sel ? 'Editar regra' : 'Nova regra'} largura="max-w-xl" {form} classe="">
  <div class="grade-form">
    <Campo rotulo="Começo do CNAE" obrigatorio erro={form.de('cnae_prefixo', 'De 2 a 7 dígitos do CNAE')} dica="2 a 7 dígitos: 41 pega toda a construção de edifícios; 4322302 só uma subclasse">
      <input class="input font-mono" bind:value={d.cnae_prefixo} placeholder="ex.: 4731" />
    </Campo>
    <Campo rotulo="Necessidade" obrigatorio erro={form.de('tema', 'Escolha uma necessidade da lista')}>
      <select class="input" bind:value={d.tema}>
        <option value="">Escolha…</option>
        {#each temas as t (t.codigo)}<option value={t.codigo}>{t.rotulo}{t.norma ? ` (${t.norma})` : ''}</option>{/each}
      </select>
    </Campo>
    <Campo rotulo="O que a empresa é obrigada a ter ou fazer" obrigatorio classe="inteiro" erro={form.de('exigencia', 'Escreva a exigência')}>
      <textarea class="input" rows="3" bind:value={d.exigencia} placeholder="ex.: Posto de combustível: prontuário da instalação e análise de riscos"></textarea>
    </Campo>
    <Campo rotulo="Norma ou lei"><input class="input" bind:value={d.norma} placeholder="ex.: NR-20" /></Campo>
    {#if doErp.length}
      <Campo rotulo="Serviço do Eng ERP que atende" dica="o Raio-X indica este serviço quando a obrigação aparece">
        <select class="input" bind:value={d.servico_codigo_erp} data-servico-erp>
          <option value="">— pela necessidade (como antes) —</option>
          {#each doErp as s (s.id)}<option value={s.codigo_erp}>{s.codigo_erp} · {s.nome}</option>{/each}
        </select>
      </Campo>
    {/if}
  </div>
  {#snippet acoes()}
    {#if sel}<button class="btn btn-perigo mr-auto" onclick={arquivar}>Arquivar</button>{/if}
  {/snippet}
</FormModal>
