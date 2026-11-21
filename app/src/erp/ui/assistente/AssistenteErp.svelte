<script lang="ts">
  // O assistente da primeira abertura do Eng ERP (fase 7 do acabamento, F7-R05): empresa, custo da
  // hora, catálogo, clientes e tela inicial, no molde comum (`$lib/ui/assistente/MoldeAssistente`).
  // Cada passo é um componente com `salvar()`, chamado em "Próximo". Abrir e fechar: `../../assistente.svelte.ts`.
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import MoldeAssistente from '$lib/ui/assistente/MoldeAssistente.svelte';
  import { tratarErro } from '../../api';
  import { fecharAssistente } from '../../assistente.svelte';
  import { caminhoInicial } from '../../recentes';
  import PassoCatalogo from './PassoCatalogo.svelte';
  import PassoClientes from './PassoClientes.svelte';
  import PassoCustoHora from './PassoCustoHora.svelte';
  import PassoEmpresa from './PassoEmpresa.svelte';
  import PassoTelaInicial from './PassoTelaInicial.svelte';

  const PASSOS = [
    { id: 'empresa', rotulo: 'Empresa', explicacao: 'O nome, o CNPJ e o CREA saem nos orçamentos e nos contratos.' },
    { id: 'hora', rotulo: 'Custo da hora', explicacao: 'O que o mês custa dividido pelas horas que você vende: a base do preço dos serviços.' },
    { id: 'catalogo', rotulo: 'Catálogo', explicacao: 'Marque os serviços que a empresa vende; eles entram no catálogo a partir dos modelos prontos.' },
    { id: 'clientes', rotulo: 'Clientes', explicacao: 'Traga do Eng CRM ou cadastre os primeiros; o resto se completa na ficha de cada um.' },
    { id: 'inicio', rotulo: 'Tela inicial', explicacao: 'O que o Eng ERP abre todo dia.' },
  ];
  let atual = $state(0);
  // o componente do passo aberto (cada um expõe `salvar`)
  let passo = $state<{ salvar: () => Promise<boolean> } | undefined>();

  async function terminar(mensagem: string) {
    try {
      await fecharAssistente();
      toast.ok(mensagem);
      ir(caminhoInicial());
    } catch (e) {
      tratarErro(e);
    }
  }
</script>

<MoldeAssistente programa="erp" passos={PASSOS} bind:atual avancar={() => passo?.salvar() ?? Promise.resolve(true)}
  onpular={() => terminar('Assistente pulado: ele volta pela engrenagem, em Primeira abertura')} onconcluir={() => terminar('Tudo pronto')}>
  {#key atual}
    {#if PASSOS[atual].id === 'empresa'}<PassoEmpresa bind:this={passo} />
    {:else if PASSOS[atual].id === 'hora'}<PassoCustoHora bind:this={passo} />
    {:else if PASSOS[atual].id === 'catalogo'}<PassoCatalogo bind:this={passo} />
    {:else if PASSOS[atual].id === 'clientes'}<PassoClientes bind:this={passo} />
    {:else}<PassoTelaInicial bind:this={passo} />
    {/if}
  {/key}
</MoldeAssistente>
