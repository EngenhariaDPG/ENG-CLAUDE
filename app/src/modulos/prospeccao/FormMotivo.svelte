<script lang="ts">
  import { chamar } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { FORCA_TIPO_MOTIVO, TIPOS_MOTIVO } from '$lib/formato';
  import type { Motivo, Servico, TipoMotivo } from '$lib/tipos';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import Campo from '$lib/ui/Campo.svelte';

  let { aberto = $bindable(false), motivo = null, onsalvo }: { aberto?: boolean; motivo?: Motivo | null; onsalvo?: () => void } = $props();
  let servicos = $state<Servico[]>([]);
  let d = $state({ tipo: 'obrigacao_fiscalizada' as TipoMotivo, descricao: '', referencia: '', forca: 5, servicos: [] as number[] });

  $effect(() => {
    if (aberto) {
      chamar('servico_listar').then((s) => (servicos = s)).catch(() => {});
      d = motivo
        ? { tipo: motivo.tipo, descricao: motivo.descricao, referencia: motivo.referencia ?? '', forca: motivo.forca, servicos: [...motivo.servicos] }
        : { tipo: 'obrigacao_fiscalizada', descricao: '', referencia: '', forca: 5, servicos: [] };
    }
  });

  const maxima = $derived(FORCA_TIPO_MOTIVO[d.tipo] ?? 1);
  const exigeRef = $derived(['obrigacao_fiscalizada', 'exigencia_terceiro', 'obrigacao_sem_fiscalizacao'].includes(d.tipo));
  const efetiva = $derived(Math.min(d.forca, maxima, exigeRef && !d.referencia.trim() ? 2 : 5));

  const form = new Formulario(async () => {
    await chamar('motivo_salvar', { id: motivo?.id ?? null, dados: { ...d, referencia: d.referencia || null } });
    toast.ok('Motivo salvo');
    aberto = false;
    onsalvo?.();
  });
</script>

<FormModal bind:aberto titulo={motivo ? 'Editar motivo de compra' : 'Novo motivo de compra'} {form} classe="">
  <div class="grade-form">
    <Campo rotulo="Tipo" classe="inteiro">
      <select class="input" bind:value={d.tipo} onchange={() => (d.forca = FORCA_TIPO_MOTIVO[d.tipo])}>
        {#each Object.entries(TIPOS_MOTIVO) as [k, v] (k)}<option value={k}>{v} (força {FORCA_TIPO_MOTIVO[k]})</option>{/each}
      </select>
    </Campo>
    <Campo rotulo="Por que o cliente compra" obrigatorio classe="inteiro">
      <textarea class="input" rows="2" bind:value={d.descricao} placeholder="Ex.: forno de padaria precisa de laudo para o alvará"></textarea>
    </Campo>
    <Campo rotulo="Referência" classe="inteiro" dica={exigeRef ? 'Norma, lei, contrato ou exigência: sem referência a força fica no máximo 2' : 'Opcional'}>
      <input class="input" bind:value={d.referencia} placeholder="Ex.: NR-13, Lei 13.589/2018, exigência da seguradora" />
    </Campo>
    <Campo rotulo="Força (1–5)" dica="Pode diminuir para a sua região; não passa da força do tipo">
      <input class="input w-24" type="number" min="1" max={maxima} bind:value={d.forca} />
    </Campo>
    <div class="self-end pb-2 text-[13px]">Força que vale: <b>{efetiva}</b></div>
    <div class="inteiro">
      <span class="rotulo">Serviços que atendem este motivo</span>
      <div class="flex flex-wrap gap-x-4 gap-y-1">
        {#each servicos as s (s.id)}
          <label class="flex items-center gap-1.5 text-[12px]"><input type="checkbox" checked={d.servicos.includes(s.id)}
            onchange={() => (d.servicos = d.servicos.includes(s.id) ? d.servicos.filter((x) => x !== s.id) : [...d.servicos, s.id])} />{s.nome}</label>
        {/each}
      </div>
    </div>
  </div>
</FormModal>
