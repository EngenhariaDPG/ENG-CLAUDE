<script lang="ts">
  // A empresa da obra do CNO (fase 30, F30-R03): a empresa responsável na base da Receita, com o Raio-X feito pelas
  // regras e pelas bases importadas (sem internet e sem gravar). "Raio-X completo" cadastra a empresa nas empresas
  // (se ainda não está) e abre a ficha dela na aba Raio-X, que usa a internet e a IA.
  import { chamar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { cnpj } from '$lib/formato';
  import type { ObraNaLista, RaioXGravado } from '$lib/tipos';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Modal from '$lib/ui/Modal.svelte';
  import RaioX from './RaioX.svelte';

  let { obra = $bindable(null) }: { obra: ObraNaLista | null } = $props();

  let aberto = $state(false);
  let carregando = $state(false);
  let raio = $state<RaioXGravado | null>(null);
  let abrindo = $state(false);

  // a obra escolhida abre a janela e pede o Raio-X da empresa dela
  $effect(() => {
    const o = obra;
    if (!o) return;
    aberto = true;
    carregando = true;
    raio = null;
    chamar('obra_cno_raio_x', { cno: o.cno })
      .then((r) => {
        if (obra?.cno === o.cno) raio = r;
      })
      .catch(tratarErro)
      .finally(() => (carregando = false));
  });
  // fechou a janela: esquece a obra (a mesma obra pode ser aberta de novo)
  $effect(() => {
    if (!aberto) obra = null;
  });

  /** Cadastra a empresa (se preciso) e abre a ficha dela no Raio-X. */
  async function completo() {
    if (!obra) return;
    abrindo = true;
    try {
      const id = await chamar('obra_cno_empresa', { cno: obra.cno });
      aberto = false;
      ir(`/empresas/${id}?aba=raiox`);
    } catch (e) {
      tratarErro(e);
    } finally {
      abrindo = false;
    }
  }
</script>

<Modal bind:aberto titulo={obra?.nome_empresarial ? `Empresa da obra: ${obra.nome_empresarial}` : 'Empresa da obra'} largura="max-w-3xl">
  <div data-empresa-da-obra>
    {#if carregando}
      <Carregando />
    {:else if raio}
      <p class="mb-2 t-legenda text-texto-3">Da base da Receita e das bases importadas, sem internet. O Raio-X completo pesquisa também o site, o Google Maps e as fontes públicas na internet.</p>
      <RaioX {raio} />
    {:else if obra}
      <p class="t-texto" data-fora-da-base>O CNPJ {cnpj(obra.cnpj_responsavel ?? '')} não está na base da Receita importada neste computador.</p>
      <p class="mt-1 t-legenda text-texto-3">Importe a UF da empresa em Configurações → Base da Receita, ou faça o Raio-X completo (ele consulta o CNPJ na internet).</p>
    {/if}
  </div>
  {#snippet rodape()}
    {#if obra?.empresa_id}<a class="btn btn-fantasma" href="#/empresas/{obra.empresa_id}">Ver nas empresas</a>{/if}
    <button class="btn btn-primario" disabled={abrindo || carregando} onclick={completo} data-raio-x-completo>Raio-X completo</button>
  {/snippet}
</Modal>
