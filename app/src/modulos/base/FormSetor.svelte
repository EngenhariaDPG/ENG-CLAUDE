<script lang="ts">
  import { chamar } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { CnaeOficial, Setor } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import SeletorCnae from './SeletorCnae.svelte';

  let {
    aberto = $bindable(false),
    setor = null,
    onsalvo,
  }: { aberto?: boolean; setor?: Setor | null; onsalvo?: (s: Setor) => void } = $props();

  let d = $state({ nome: '', observacao: '', palavras: '', incluir_secundarios: false });
  let cnaes = $state<CnaeOficial[]>([]);

  $effect(() => {
    if (aberto) {
      d = setor
        ? { nome: setor.nome, observacao: setor.observacao ?? '', palavras: setor.palavras ?? '', incluir_secundarios: setor.incluir_secundarios }
        : { nome: '', observacao: '', palavras: '', incluir_secundarios: false };
      cnaes = setor ? [...setor.cnaes] : [];
    }
  });

  const form = new Formulario(async () => {
    const r = await chamar('setor_salvar', {
      id: setor?.id ?? null,
      dados: { nome: d.nome, observacao: d.observacao || null, palavras: d.palavras || null, incluir_secundarios: d.incluir_secundarios, cnaes: cnaes.map((c) => c.codigo) },
    });
    toast.ok(setor ? 'Setor atualizado' : 'Setor cadastrado');
    aberto = false;
    onsalvo?.(r);
  });
</script>

<FormModal bind:aberto titulo={setor ? `Editar setor` : 'Novo setor'} largura="max-w-2xl" {form} rotulo="Salvar setor" classe="space-y-3">
  <Campo rotulo="Nome do setor" obrigatorio><input class="input" bind:value={d.nome} placeholder="Ex.: Construtoras, Usinagem e metalurgia, Padarias" /></Campo>
  <div>
    <div class="rotulo">Atividades (CNAE) <span class="font-normal text-texto-3">— da tabela oficial do IBGE; ao menos uma</span></div>
    <SeletorCnae bind:cnaes />
    <label class="mt-2 flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={d.incluir_secundarios} /> Incluir empresas que têm a atividade como secundária</label>
  </div>
  <Campo rotulo="Palavras no nome (opcional)" dica="Separadas por vírgula. Empresas com estas palavras na razão social ou no nome fantasia também entram, mesmo com CNAE diferente.">
    <input class="input" bind:value={d.palavras} placeholder="construtora, incorporadora" />
  </Campo>
  <Campo rotulo="Observação"><textarea class="input" rows="2" bind:value={d.observacao}></textarea></Campo>
</FormModal>
