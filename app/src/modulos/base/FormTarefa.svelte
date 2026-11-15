<script lang="ts">
  import { chamar } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { hojeISO } from '$lib/formato';
  import type { Tarefa } from '$lib/tipos';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import SeletorEmpresa from '$lib/ui/SeletorEmpresa.svelte';

  let {
    aberto = $bindable(false),
    empresaId = null,
    empresaNome = '',
    oportunidadeId = null,
    onsalvo,
  }: { aberto?: boolean; empresaId?: number | null; empresaNome?: string; oportunidadeId?: number | null; onsalvo?: (t: Tarefa) => void } = $props();

  let d = $state({ titulo: '', descricao: '', data: hojeISO(), prioridade: '2', empresa_id: null as number | null });

  $effect(() => {
    if (aberto) {
      form.limpar();
      d = { titulo: '', descricao: '', data: hojeISO(), prioridade: '2', empresa_id: empresaId };
    }
  });

  const form = new Formulario(async () => {
    const t = await chamar('tarefa_criar', {
      dados: { ...d, prioridade: Number(d.prioridade), descricao: d.descricao || null, oportunidade_id: oportunidadeId },
    });
    toast.ok('Tarefa criada');
    aberto = false;
    onsalvo?.(t);
  });
</script>

<FormModal bind:aberto titulo="Nova tarefa" {form} rotulo="Criar">
  <Campo rotulo="O que fazer" obrigatorio classe="inteiro" erro={form.de('titulo', 'Obrigatório')}>
    <input class="input" bind:value={d.titulo} placeholder="Ex.: Ligar para o Sr. Paulo sobre a renovação" />
  </Campo>
  <Campo rotulo="Data"><input class="input" type="date" bind:value={d.data} /></Campo>
  <Campo rotulo="Prioridade">
    <select class="input" bind:value={d.prioridade}>
      <option value="1">Urgente</option><option value="2">Normal</option><option value="3">Baixa</option>
    </select>
  </Campo>
  {#if !oportunidadeId}
    <Campo rotulo="Empresa (opcional)" classe="inteiro">
      {#key aberto}<SeletorEmpresa bind:empresaId={d.empresa_id} nome={empresaNome} disabled={!!empresaId} />{/key}
    </Campo>
  {/if}
  <Campo rotulo="Detalhes" classe="inteiro"><textarea class="input min-h-16" bind:value={d.descricao}></textarea></Campo>
</FormModal>
