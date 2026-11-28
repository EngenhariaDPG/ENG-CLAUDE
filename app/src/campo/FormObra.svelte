<script lang="ts">
  // A ficha da obra no celular (fase 8): a obra nova (F8-R11 passo 2) ou a correção de uma obra (F8-R12
  // passo 3). Grava só no celular, como mudança; o ERP importa depois ("Vindos do celular").
  // Usada sozinha (tela "Nova obra") e dentro do equipamento novo (`embutida`: sem os botões).
  import type { DadosObra } from '../erp/gerado/api';

  let {
    dados = $bindable(),
    embutida = false,
    onsalvar,
    oncancelar,
  }: { dados: DadosObra; embutida?: boolean; onsalvar?: () => void; oncancelar?: () => void } = $props();

  // campos de texto: vazio vira `null` na hora de gravar (a conferência do ERP faz o mesmo)
  const campos: [keyof DadosObra, string, string][] = [
    ['endereco', 'Endereço', 'Rua e número'],
    ['cidade', 'Cidade', ''],
    ['uf', 'UF', 'MG'],
    ['construtora', 'Construtora', 'Quem alugou o equipamento'],
    ['contato_nome', 'Contato no canteiro', 'Nome'],
    ['contato_telefone', 'Telefone do contato', '(32) 90000-0000'],
    // F9-R01: o número do Cadastro Nacional de Obras (o ERP confere a situação na Receita)
    ['cno', 'Número do CNO', '00.000.00000/00'],
  ];
</script>

<div class="space-y-2" data-form-obra>
  <label class="block t-legenda text-texto-2">Nome da obra
    <input class="input mt-1 w-full" bind:value={dados.nome} placeholder="Residencial Exemplo, torre B" data-obra-nome />
  </label>
  {#each campos as [chave, rotulo, dica] (chave)}
    <label class="block t-legenda text-texto-2">{rotulo}
      <input class="input mt-1 w-full" value={dados[chave] ?? ''} placeholder={dica} data-obra={chave}
        oninput={(e) => (dados[chave] = (e.currentTarget.value || null) as never)} />
    </label>
  {/each}
  {#if !embutida}
    <div class="flex gap-2 pt-2">
      <button class="btn btn-primario min-h-11 flex-1 justify-center" disabled={!dados.nome.trim()} onclick={onsalvar} data-salvar-obra>Salvar no celular</button>
      <button class="btn min-h-11" onclick={oncancelar}>Cancelar</button>
    </div>
  {/if}
</div>
