<script lang="ts">
  // "Novo projeto": a ficha; ao criar, abre o projeto. Pela ficha do cliente, ele vem travado.
  import { chamar } from '../api';
  import type { DadosProjeto } from '../gerado/api';
  import { paraErro } from '$lib/canal';
  import { hojeISO } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import Ficha from '../telas/projetos/Ficha.svelte';

  let { aberto = $bindable(false), cliente = null }: { aberto?: boolean; cliente?: number | null } = $props();

  const vazio = (): DadosProjeto => ({
    parceiro_id: cliente ?? 0, titulo: '', descricao: null, responsavel: null, local: null, inicio: hojeISO(),
    entrega_prevista: null, valor_previsto: null, calendario: 'uteis', observacoes: null,
  });
  let dados = $state<DadosProjeto>(vazio());
  let erros = $state<Record<string, string>>({});
  let ocupado = $state(false);

  $effect(() => {
    if (aberto) {
      dados = vazio();
      erros = {};
    }
  });

  async function criar() {
    erros = {};
    if (!dados.parceiro_id) {
      erros = { parceiro_id: 'Escolha o cliente' };
      return;
    }
    ocupado = true;
    try {
      const p = await chamar('projeto_salvar', { dados });
      toast.ok(`Projeto ${p.resumo.codigo} criado`);
      aberto = false;
      ir(`/projetos/${p.resumo.id}`);
    } catch (e) {
      const err = paraErro(e);
      if (err.campo) erros = { [err.campo]: err.message };
      toast.erro(err.message);
    } finally {
      ocupado = false;
    }
  }
</script>

<Modal bind:aberto titulo="Novo projeto" largura="max-w-2xl" onenviar={criar}>
  <Ficha bind:dados clienteTravado={!!cliente} {erros} />
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-primario" disabled={ocupado} onclick={criar}>Criar o projeto</button>
  {/snippet}
</Modal>
