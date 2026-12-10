<script lang="ts">
  // O Eng Campo (fase 8; 1.1: etapa G; fase 15: a navegação por ícones): a casca de celular, sem o menu do ERP.
  // Abre na tela inicial de ícones (F15-R01); cada parte é uma tela da pilha (`navegacao.svelte.ts`), e o voltar do
  // Android volta uma tela. As partes:
  //   Equipamentos — a cópia do ERP com as mudanças do celular por cima; a ficha, a inspeção e as correções;
  //   Clientes e Obras — a lista, a ficha e o cadastro (a obra com o GPS) (F15-R02 e F15-R03);
  //   Inspeções   — as do celular e as últimas do ERP: ver, o PDF e corrigir (F15-R05);
  //   Para enviar — as inspeções e as mudanças; no Wi-Fi do escritório, manda tudo e baixa os dados de novo;
  //   Ajustes     — o pareamento (ler o código QR do ERP) e os dados do relatório.
  // Fase 13 (F13-R01 e F13-R03): no primeiro uso, "Começar sem o computador" libera tudo sem parear.
  import { onMount } from 'svelte';
  import { toast } from '$lib/toast.svelte';
  import Toasts from '$lib/ui/Toasts.svelte';
  import FazerInspecao from '../erp/ui/inspecao/FazerInspecao.svelte';
  import Ajustes from './Ajustes.svelte';
  import Clientes from './Clientes.svelte';
  import CorrigirInspecao from './CorrigirInspecao.svelte';
  import Laudo from './Laudo.svelte';
  import Modelos from './Modelos.svelte';
  import EditarModelo from './EditarModelo.svelte';
  import EditarObra from './EditarObra.svelte';
  import FichaCliente from './FichaCliente.svelte';
  import FichaEquipamento from './FichaEquipamento.svelte';
  import FichaObra from './FichaObra.svelte';
  import FormCliente from './FormCliente.svelte';
  import Inicio from './Inicio.svelte';
  import Inspecoes from './Inspecoes.svelte';
  import ListaEquipamentos from './ListaEquipamentos.svelte';
  import NovoEquipamento from './NovoEquipamento.svelte';
  import Obras from './Obras.svelte';
  import ParaEnviar from './ParaEnviar.svelte';
  import Parear from './Parear.svelte';
  import VerInspecao from './VerInspecao.svelte';
  import { avisoDaUltima } from './inspecoes';
  import { aEnviar, campo, carregar, servicoDoCampo } from './nucleo.svelte';
  import { atual, inicio, ir, ligarHistorico, nav, TITULO, trocar, voltar } from './navegacao.svelte';

  const tela = $derived(atual());
  const paraEnviar = $derived(aEnviar());
  const semComputador = $derived(!campo.pareamento && !!campo.dados);

  onMount(async () => {
    ligarHistorico();
    await carregar();
    // o primeiro uso: parear ou começar sem o computador
    if (!campo.pareamento && !campo.dados) ir({ nome: 'parear' });
  });

  /** A inspeção concluída: o aviso e a lista do que espera o envio. */
  function concluida() {
    toast.ok(semComputador ? 'Inspeção guardada no celular: gere o relatório; ela vai para o ERP ao parear' : 'Inspeção guardada no celular: gere o relatório ou sincronize no escritório');
    trocar({ nome: 'fila' });
  }
</script>

<div class="mx-auto min-h-screen max-w-xl bg-fundo text-texto" data-campo data-tela={tela.nome}>
  <header class="sticky top-0 z-10 flex min-h-14 items-center gap-1 border-b border-borda bg-superficie px-2 py-2">
    {#if nav.pilha.length > 1}
      <button class="flex h-11 w-11 items-center justify-center rounded-[4px] text-xl active:bg-superficie-2" aria-label="Voltar" onclick={voltar} data-voltar>‹</button>
    {/if}
    <button class="min-h-11 px-2 font-semibold" onclick={() => inicio()} data-ir-inicio>Eng Campo</button>
    {#if tela.nome !== 'inicio'}<span class="truncate t-legenda text-texto-2">{TITULO[tela.nome]}</span>{/if}
    <span class="flex-1"></span>
    {#if campo.dados && tela.nome !== 'fila'}
      <button class="btn btn-sm {paraEnviar ? 'border-alerta text-alerta' : ''}" data-ir-fila onclick={() => ir({ nome: 'fila' })}>Para enviar ({paraEnviar})</button>
    {/if}
  </header>

  <main class="p-4">
    {#if !campo.pronto}
      <p class="t-legenda text-texto-3">Abrindo…</p>
    {:else if tela.nome === 'inicio'}
      <Inicio />
    {:else if tela.nome === 'parear'}
      <Parear />
    {:else if tela.nome === 'ajustes'}
      <Ajustes />
    {:else if tela.nome === 'fila'}
      <ParaEnviar />
    {:else if tela.nome === 'equipamentos'}
      <ListaEquipamentos />
    {:else if tela.nome === 'equipamento'}
      {#key tela.id}<FichaEquipamento id={tela.id} oninspecionar={(id) => ir({ nome: 'inspecionar', id })} />{/key}
    {:else if tela.nome === 'novo-equipamento'}
      <NovoEquipamento onpronto={(id) => trocar({ nome: 'equipamento', id })} oncancelar={voltar} />
    {:else if tela.nome === 'inspecionar'}
      <FazerInspecao equipamento={tela.id} servico={servicoDoCampo} onconcluida={concluida} aviso={avisoDaUltima(tela.id, campo.mudancas)} />
    {:else if tela.nome === 'clientes'}
      <Clientes />
    {:else if tela.nome === 'cliente'}
      {#key tela.id}<FichaCliente id={tela.id} />{/key}
    {:else if tela.nome === 'cliente-form'}
      {#key tela.id}<FormCliente id={tela.id} />{/key}
    {:else if tela.nome === 'obras'}
      <Obras />
    {:else if tela.nome === 'obra'}
      {#key tela.id}<FichaObra id={tela.id} />{/key}
    {:else if tela.nome === 'obra-form'}
      {#key tela.id}<EditarObra id={tela.id} />{/key}
    {:else if tela.nome === 'inspecoes'}
      <Inspecoes />
    {:else if tela.nome === 'inspecao'}
      {#key tela.uuid}<VerInspecao uuid={tela.uuid} />{/key}
    {:else if tela.nome === 'corrigir-inspecao'}
      {#key tela.uuid}<CorrigirInspecao uuid={tela.uuid} />{/key}
    {:else if tela.nome === 'laudo'}
      {#key tela.uuid}<Laudo uuid={tela.uuid} />{/key}
    {:else if tela.nome === 'modelos'}
      <Modelos />
    {:else if tela.nome === 'modelo'}
      {#key `${tela.id}-${tela.pronto}`}<EditarModelo id={tela.id} pronto={tela.pronto} />{/key}
    {/if}
  </main>
</div>
<Toasts />
