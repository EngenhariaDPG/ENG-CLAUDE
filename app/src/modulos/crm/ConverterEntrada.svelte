<script lang="ts">
  // O contato vira oportunidade: serviço e valor; a empresa é achada pelo CNPJ ou cadastrada.
  import { chamar } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import { paraDecimal } from '$lib/formato';
  import type { Entrada, Servico } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import SeletorEmpresa from '$lib/ui/SeletorEmpresa.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  let { entrada, onfechar }: { entrada: Entrada; onfechar: () => void } = $props();
  let aberto = $state(true);
  $effect(() => {
    if (!aberto) onfechar();
  });
  // svelte-ignore state_referenced_locally
  const e = entrada;
  let servicos = $state<Servico[]>([]);
  chamar('servico_listar').then((s) => (servicos = s)).catch(() => {});
  let d = $state({ servico_id: e.servico_id === null ? '' : String(e.servico_id), valor: '', titulo: '', empresa_id: null as number | null });

  const form = new Formulario(async () => {
    const op = await chamar('entrada_converter', {
      id: e.id,
      dados: { servico_id: d.servico_id ? Number(d.servico_id) : null, valor_estimado: paraDecimal(d.valor), titulo: d.titulo || null, empresa_id: d.empresa_id },
    });
    toast.ok(`Oportunidade ${op.codigo} criada`);
    aberto = false;
    ir(`/oportunidades/${op.id}`);
  });
</script>

<FormModal bind:aberto titulo={`Virar oportunidade: ${e.nome ?? e.empresa_nome ?? 'contato'}`} {form} rotulo="Criar oportunidade">
  <Campo rotulo="Serviço do catálogo" obrigatorio erro={form.de('servico_id', 'Escolha o serviço')}>
    <select class="input" bind:value={d.servico_id}><option value="">Escolha…</option>{#each servicos as s (s.id)}<option value={String(s.id)}>{s.nome}</option>{/each}</select>
  </Campo>
  <Campo rotulo="Valor estimado"><input class="input" bind:value={d.valor} placeholder="R$" /></Campo>
  <Campo rotulo="Empresa já cadastrada" classe="inteiro" dica={`Vazio: ${e.cnpj ? 'acha pelo CNPJ ou ' : ''}cadastra "${e.empresa_nome ?? e.nome ?? ''}"`} erro={form.de('empresa_id', 'Escolha a empresa')}>
    <SeletorEmpresa bind:empresaId={d.empresa_id} />
  </Campo>
  <Campo rotulo="Título" classe="inteiro" dica="Vazio: serviço — quem"><input class="input" bind:value={d.titulo} /></Campo>
  <p class="inteiro text-[11px] text-texto-3">A origem fica "cliente procurou" com o canal{e.anuncio ? ` e o anúncio (${e.anuncio})` : ''}; a pessoa vira o contato principal da empresa.</p>
</FormModal>
