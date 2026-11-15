<script lang="ts">
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario, recusar } from '$lib/kit/formulario.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import CampoValor from '$lib/ui/CampoValor.svelte';
  import SeletorEmpresa from '$lib/ui/SeletorEmpresa.svelte';
  import { chamar } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { ESTAGIOS, ORIGENS_COMERCIAIS, hojeISO, somarDias } from '$lib/formato';
  import type { Estagio, Oportunidade, OrigemComercial, Parceiro, Servico } from '$lib/tipos';

  let { aberto = $bindable(false), oportunidade = null, empresaId = null, empresaNome = '', onsalvo }:
    { aberto?: boolean; oportunidade?: Oportunidade | null; empresaId?: number | null; empresaNome?: string; onsalvo?: (o: Oportunidade) => void } = $props();

  let servicos = $state<Servico[]>([]);
  let parceiros = $state<Parceiro[]>([]);
  let parceiroId = $state('');
  let d = $state({ empresa_id: null as number | null, titulo: '', servico_id: '' as string, valor_estimado: null as string | null, estagio: 'prospeccao' as Estagio, proxima_atividade_em: '', origem_comercial: '' as OrigemComercial | '', origem_detalhe: '' });
  let nomeInicial = $state('');

  $effect(() => {
    if (aberto) {
      form.limpar();
      chamar('servico_listar').then((s) => (servicos = s)).catch(() => {});
      chamar('parceiro_listar', {}).then((p) => (parceiros = p)).catch(() => {});
      parceiroId = oportunidade?.parceiro_id ? String(oportunidade.parceiro_id) : '';
      if (oportunidade) {
        d = { empresa_id: oportunidade.empresa_id, titulo: oportunidade.titulo, servico_id: oportunidade.servico_id ? String(oportunidade.servico_id) : '',
              valor_estimado: oportunidade.valor_estimado, estagio: oportunidade.estagio, proxima_atividade_em: oportunidade.proxima_atividade_em ?? '',
              origem_comercial: oportunidade.origem_comercial ?? '', origem_detalhe: oportunidade.origem_detalhe ?? '' };
        nomeInicial = oportunidade.empresa_nome ?? '';
      } else {
        d = { empresa_id: empresaId, titulo: '', servico_id: '', valor_estimado: null, estagio: 'prospeccao', proxima_atividade_em: somarDias(hojeISO(), 2), origem_comercial: '', origem_detalhe: '' };
        nomeInicial = empresaNome;
      }
    }
  });

  function escolherServico() {
    const s = servicos.find((x) => String(x.id) === d.servico_id);
    if (s && !d.titulo) d.titulo = s.nome;
    if (s && (!d.valor_estimado || d.valor_estimado === '0') && Number(s.preco_base) > 0) d.valor_estimado = s.preco_base;
  }

  const form = new Formulario(async () => {
    if (!d.empresa_id) recusar('empresa_id', 'Escolha a empresa');
    if (!d.origem_comercial) recusar('origem_comercial', 'Informe de onde veio a oportunidade');
    const dados = { ...d, servico_id: d.servico_id ? Number(d.servico_id) : null, proxima_atividade_em: d.proxima_atividade_em || null,
      origem_detalhe: d.origem_detalhe || null, origem_comercial: d.origem_comercial || null,
      parceiro_id: (d.origem_comercial === 'indicacao' || d.origem_comercial === 'parceiro') && parceiroId ? Number(parceiroId) : null };
    const r = oportunidade
      ? await chamar('oportunidade_editar', { id: oportunidade.id, dados })
      : await chamar('oportunidade_criar', { dados });
    toast.ok(oportunidade ? 'Oportunidade atualizada' : `Oportunidade ${r.codigo} criada`);
    aberto = false;
    onsalvo?.(r);
  });
</script>

<FormModal bind:aberto titulo={oportunidade ? `Editar ${oportunidade.codigo}` : 'Nova oportunidade'} {form}>
  <Campo rotulo="Empresa" obrigatorio classe="inteiro">
    {#key aberto}
      <SeletorEmpresa bind:empresaId={d.empresa_id} nome={nomeInicial} erro={form.erro === 'empresa_id'} disabled={!!oportunidade || !!empresaId} />
    {/key}
  </Campo>
  <Campo rotulo="Serviço" obrigatorio classe="inteiro" erro={form.de('servico_id', 'Escolha o serviço do catálogo')} dica="Não achou? Cadastre em Catálogo de serviços">
    <select class="input" bind:value={d.servico_id} onchange={escolherServico}>
      <option value="">— escolha o serviço —</option>
      {#each servicos as s (s.id)}<option value={String(s.id)}>{s.nome}</option>{/each}
    </select>
  </Campo>
  <Campo rotulo="Título" obrigatorio classe="inteiro" erro={form.de('titulo', 'Obrigatório')}>
    <input class="input" bind:value={d.titulo} placeholder="Ex.: Plano de rigging — içamento do tanque" />
  </Campo>
  <Campo rotulo="De onde veio" obrigatorio erro={form.de('origem_comercial', 'Obrigatório: é o que mostra qual canal vende')}>
    <select class="input" bind:value={d.origem_comercial}>
      <option value="">Escolha…</option>
      {#each Object.entries(ORIGENS_COMERCIAIS) as [k, v] (k)}<option value={k}>{v}</option>{/each}
    </select>
  </Campo>
  {#if d.origem_comercial === 'indicacao' || d.origem_comercial === 'parceiro'}
    <Campo rotulo="Parceiro que indicou" dica="Cadastre em Parceiros; conta nas indicações dele">
      <select class="input" bind:value={parceiroId}>
        <option value="">— nenhum cadastrado —</option>
        {#each parceiros as p (p.id)}<option value={String(p.id)}>{p.nome}</option>{/each}
      </select>
    </Campo>
  {/if}
  <Campo rotulo="Detalhe da origem" dica={d.origem_comercial === 'indicacao' ? 'Quem indicou' : d.origem_comercial === 'parceiro' ? 'Qual parceiro' : 'Opcional'}>
    <input class="input" bind:value={d.origem_detalhe} />
  </Campo>
  <Campo rotulo="Valor estimado" erro={form.de('valor_estimado', 'Valor inválido')}>
    <CampoValor bind:valor={d.valor_estimado} />
  </Campo>
  {#if !oportunidade}
    <Campo rotulo="Estágio">
      <select class="input" bind:value={d.estagio}>
        {#each ['prospeccao', 'qualificacao', 'visita_tecnica', 'proposta', 'negociacao'] as e (e)}<option value={e}>{ESTAGIOS[e]}</option>{/each}
      </select>
    </Campo>
  {/if}
  <Campo rotulo="Próximo follow-up" dica="Vira tarefa na agenda"><input class="input" type="date" bind:value={d.proxima_atividade_em} /></Campo>
</FormModal>
