<script lang="ts">
  // "Novo equipamento" na janela curta (fase 8, F8-R01): a locadora dona, o tipo e como chamar o
  // equipamento. O resto (fabricante, série, campos próprios do tipo, a obra com a liberação inicial)
  // se completa na ficha, que abre depois de criar. Pela ficha do cliente, ele vem travado.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { DadosEquipamento, TipoEquipamento } from '../../gerado/api';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario, recusar } from '$lib/kit/formulario.svelte';
  import EscolherCliente from './EscolherCliente.svelte';

  let { aberto = $bindable(false), cliente = null }: { aberto?: boolean; cliente?: number | null } = $props();
  let tipos = $state<TipoEquipamento[]>([]);
  const vazio = (): DadosEquipamento => ({
    parceiro_id: cliente ?? 0, tipo_id: tipos[0]?.id ?? 0, identificacao: '', fabricante: null, modelo: null,
    numero_serie: null, capacidade: null, campos: {}, observacoes: null,
  });
  let d = $state<DadosEquipamento>(vazio());
  onMount(() => {
    chamar('equipamento_tipo_listar', {}).then((l) => {
      tipos = l;
      if (!d.tipo_id && l[0]) d.tipo_id = l[0].id;
    }, tratarErro);
  });

  $effect(() => {
    if (!aberto) return;
    form.limpar();
    d = vazio();
  });

  const form = new Formulario(async () => {
    if (!d.parceiro_id) recusar('parceiro_id', 'Escolha a locadora');
    const e = await chamar('equipamento_salvar', { dados: d });
    toast.ok(`Equipamento ${e.resumo.codigo} criado`);
    aberto = false;
    ir(`/equipamentos/${e.resumo.id}`);
  });
</script>

<FormModal bind:aberto titulo="Novo equipamento" {form} rotulo="Criar o equipamento" rotuloSalvando="Criando…">
  <EscolherCliente bind:valor={d.parceiro_id} travado={!!cliente} erro={form.de('parceiro_id', 'Escolha a locadora')} />
  <Campo rotulo="Tipo" obrigatorio erro={form.de('tipo_id', 'Escolha o tipo')} dica="Os tipos e os campos de cada um ficam em Configurações → Inspeções">
    <select class="input" bind:value={d.tipo_id}>
      {#each tipos as t (t.id)}<option value={t.id}>{t.dados.nome}</option>{/each}
    </select>
  </Campo>
  <Campo rotulo="Como chamar" obrigatorio erro={form.de('identificacao', 'Diga como chamar o equipamento')} classe="inteiro">
    <input class="input" bind:value={d.identificacao} maxlength="120" placeholder="Ex.: Elevador 3" />
  </Campo>
</FormModal>
