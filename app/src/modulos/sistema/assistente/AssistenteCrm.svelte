<script lang="ts">
  // O assistente da primeira abertura do Eng CRM (fase 7 do acabamento, F7-R06), no molde do assistente
  // do Eng ERP: o escritório, o catálogo, o e-mail e a IA local (os dois últimos, opcionais). O escritório
  // e o catálogo gravam no "Próximo"; o e-mail e a IA são as mesmas seções das Configurações, com os
  // botões delas (conectar o Gmail, instalar a IA). Abrir e fechar: `../assistente.svelte.ts`.
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import { tratarErro } from '$lib/api';
  import MoldeAssistente from '$lib/ui/assistente/MoldeAssistente.svelte';
  import { fecharAssistente } from '../assistente.svelte';
  import ConfigEscritorio from '../ConfigEscritorio.svelte';
  import ConfigIa from '../ConfigIa.svelte';
  import ConfigEmail from '../../prospeccao/ConfigEmail.svelte';
  import PassoCatalogoCrm from './PassoCatalogoCrm.svelte';

  const PASSOS = [
    { id: 'escritorio', rotulo: 'Escritório', explicacao: 'Os dados que saem no cabeçalho das propostas. Com o CNPJ, "Buscar na Receita" preenche o resto.' },
    { id: 'catalogo', rotulo: 'Catálogo', explicacao: 'Os serviços que o escritório vende, com o preço de referência das propostas.' },
    { id: 'email', rotulo: 'E-mail', explicacao: 'Para mandar as propostas e as campanhas pelo seu Gmail e ler as respostas.', opcional: true },
    { id: 'ia', rotulo: 'IA local', explicacao: 'A IA roda neste computador, sem nuvem: escreve as mensagens e resume as conversas. Dá para instalar depois.', opcional: true },
  ];
  let atual = $state(0);
  // o componente do passo aberto que grava no "Próximo" (o escritório e o catálogo)
  let passo = $state<{ salvar: () => Promise<boolean> } | undefined>();

  async function terminar(mensagem: string) {
    try {
      await fecharAssistente();
      toast.ok(mensagem);
      ir('/');
    } catch (e) {
      tratarErro(e);
    }
  }
</script>

<MoldeAssistente programa="crm" passos={PASSOS} bind:atual avancar={() => passo?.salvar() ?? Promise.resolve(true)}
  onpular={() => terminar('Assistente pulado: ele volta pela engrenagem, em Primeira abertura')} onconcluir={() => terminar('Tudo pronto')}>
  {#key atual}
    {#if PASSOS[atual].id === 'escritorio'}<ConfigEscritorio noAssistente bind:this={passo} />
    {:else if PASSOS[atual].id === 'catalogo'}<PassoCatalogoCrm bind:this={passo} />
    {:else if PASSOS[atual].id === 'email'}<ConfigEmail />
    {:else}<ConfigIa />
    {/if}
  {/key}
</MoldeAssistente>
