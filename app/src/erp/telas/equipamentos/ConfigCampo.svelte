<script lang="ts">
  // Configurações → Eng Campo (fase 8, F8-R07): ligar o servidor de campo (a porta na rede local que
  // o celular usa no Wi-Fi do escritório), a porta e o código QR do pareamento. O celular lê o QR uma
  // vez; "Trocar a chave" desliga o celular antigo (ele precisa ler o QR novo). Também mostra o link
  // do calendário (.ics) para o Mitra ou outro calendário assinar (F8-R10).
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../../api';
  import type { PareamentoCampo } from '../../gerado/api';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  let p = $state<PareamentoCampo | null>(null);
  let porta = $state(8797);
  let equipamentos = $state<number | null>(null);

  onMount(async () => {
    try {
      p = await chamar('campo_ver', {});
      porta = p.porta;
      equipamentos = (await chamar('campo_dados', {})).equipamentos.length;
    } catch (e) {
      tratarErro(e);
    }
  });
  async function salvar(ligado: boolean, trocarChave = false) {
    const r = await executar('campo_salvar', { ligado, porta, trocar_chave: trocarChave },
      trocarChave ? 'Chave nova: leia o QR de novo no celular' : ligado ? 'Servidor de campo ligado' : 'Servidor de campo desligado');
    if (r) p = r;
  }
</script>

{#if !p}
  <Carregando />
{:else}
  <div class="space-y-4" data-config-campo>
    <p class="t-texto text-texto-2">O Eng Campo é o aplicativo do celular Android para fazer as inspeções na obra, sem internet. No Wi-Fi do
      escritório, ele baixa os equipamentos e manda as inspeções para cá.</p>
    <div class="grade-form">
      <Campo rotulo="Porta na rede local" dica="Mude só se a 8797 já estiver em uso"><input class="input w-28" type="number" min="1024" max="65535" bind:value={porta} /></Campo>
    </div>
    <div class="flex flex-wrap gap-2">
      {#if p.ligado}
        <button class="btn" onclick={() => salvar(false)}>Desligar</button>
        <button class="btn" onclick={() => salvar(true, true)}>Trocar a chave</button>
        {#if porta !== p.porta}<button class="btn btn-primario" onclick={() => salvar(true)}>Mudar a porta</button>{/if}
      {:else}
        <button class="btn btn-primario" onclick={() => salvar(true)}>Ligar o servidor de campo</button>
      {/if}
    </div>
    {#if p.ligado}
      {#if p.qr_svg}
        <div class="flex flex-wrap items-start gap-6">
          <div class="rounded-[2px] bg-white p-3" data-qr>{@html p.qr_svg}</div>
          <div class="space-y-2 t-texto">
            <p>No Eng Campo, toque em <b>Parear com o ERP</b> e aponte a câmera para o código.</p>
            <p class="t-legenda text-texto-2">Endereço: http://{p.endereco}:{p.porta} · {equipamentos ?? '…'} equipamento(s) em obra vão para o celular.</p>
            <p class="t-legenda text-texto-3">O celular e este computador precisam estar na mesma rede Wi-Fi. Se o Windows perguntar, deixe o Eng ERP usar a rede privada.</p>
            {#if p.link_ics}
              <p class="t-legenda">Link do calendário das inspeções (para o Mitra, o Google Agenda ou o Outlook assinarem):</p>
              <input class="input w-full font-mono t-legenda" readonly value={p.link_ics} onfocus={(e) => e.currentTarget.select()} data-link-ics />
            {/if}
          </div>
        </div>
      {:else}
        <p class="rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 t-legenda text-alerta">Este computador não está numa rede: ligue o Wi-Fi ou o cabo para mostrar o código.</p>
      {/if}
    {/if}
  </div>
{/if}
