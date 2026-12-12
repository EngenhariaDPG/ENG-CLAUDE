<script lang="ts">
  // Configurações > Mapas e satélite (fase 22, F22-R03): o fornecedor padrão da imagem de satélite da ficha da obra e
  // a chave de cada um, com o botão "Testar". O Esri funciona sem chave; os outros só aparecem na ficha com a chave.
  // A chave guardada não volta para a tela: o campo fica vazio com "guardada"; vazio e gravar mantém, "Apagar" apaga.
  import { abrirLink, chamar, tratarErro } from '../../api';
  import type { ConfigSatelite } from '../../gerado/api';
  import { toast } from '$lib/toast.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  /** Onde cada fornecedor dá a chave, e o que custa (para a pessoa decidir sem procurar). */
  const AJUDA: Record<string, { texto: string; url: string }> = {
    esri: { texto: 'Funciona sem chave. A chave da conta gratuita (ArcGIS Location Platform) é opcional: 2 milhões de pedaços por mês sem custo.', url: 'https://location.arcgis.com/sign-up/' },
    mapbox: { texto: 'Conta gratuita, com uma cota de imagens por mês sem custo. O Mapbox não informa a data da foto.', url: 'https://account.mapbox.com/auth/signup/' },
    google: { texto: 'Pede conta de cobrança com cartão no Google Cloud e a Map Tiles API ligada. Tem cota gratuita por mês; acima dela, cobra. Informa só o ano da foto.', url: 'https://console.cloud.google.com/google/maps-apis/' },
  };

  let c = $state<ConfigSatelite | null>(null);
  let padrao = $state('esri');
  let chaves = $state<Record<string, string>>({ esri: '', mapbox: '', google: '' });
  let testando = $state('');
  let resultado = $state<Record<string, { ok: boolean; texto: string }>>({});

  function mostrar(x: ConfigSatelite) {
    c = x;
    padrao = x.fornecedor;
    chaves = { esri: '', mapbox: '', google: '' };
  }
  $effect(() => {
    chamar('obra_satelite_config', {}).then(mostrar, tratarErro);
  });

  /** Grava o padrão e as chaves digitadas (`apagar` = a chave daquele fornecedor sai). */
  async function gravar(apagar?: string) {
    const chave = (f: string) => (apagar === f ? '' : chaves[f].trim() || null);
    try {
      mostrar(await chamar('obra_satelite_config_salvar', { fornecedor: padrao, esri: chave('esri'), mapbox: chave('mapbox'), google: chave('google') }));
      toast.ok(apagar ? 'Chave apagada' : 'Mapas e satélite gravados');
    } catch (e) {
      tratarErro(e);
    }
  }

  async function testar(f: string) {
    testando = f;
    try {
      resultado = { ...resultado, [f]: { ok: true, texto: await chamar('obra_satelite_testar', { fornecedor: f }) } };
    } catch (e) {
      resultado = { ...resultado, [f]: { ok: false, texto: (e as { mensagem?: string })?.mensagem ?? String(e) } };
    }
    testando = '';
  }
</script>

<section class="card" id="mapas" data-config-mapas>
  <div class="card-titulo">Mapas e satélite <span class="font-normal text-texto-3">a imagem da ficha da obra</span></div>
  {#if !c}
    <Carregando />
  {:else}
    <div class="space-y-4 p-4 t-texto">
      <p class="t-legenda text-texto-2">O fornecedor padrão abre a ficha da obra; lá dá para trocar na hora. Nenhum tem mensalidade.
        As fotos antigas e a data da foto vêm sempre do arquivo público do Esri.</p>
      {#each c.fornecedores as f (f.codigo)}
        <div class="rounded-[2px] border border-borda p-3" data-fornecedor-config={f.codigo}>
          <div class="mb-1 flex flex-wrap items-center gap-2">
            <label class="flex items-center gap-2 font-semibold">
              <input type="radio" name="padrao" value={f.codigo} bind:group={padrao} disabled={f.chave_obrigatoria && !f.tem_chave && !chaves[f.codigo].trim()} />
              {f.nome}
            </label>
            {#if padrao === f.codigo}<span class="t-legenda text-acento">padrão</span>{/if}
            <button class="link ml-auto t-legenda" onclick={() => abrirLink(AJUDA[f.codigo].url)}>onde pegar a chave</button>
          </div>
          <p class="mb-2 t-legenda text-texto-3">{AJUDA[f.codigo].texto}</p>
          <div class="flex flex-wrap items-center gap-2">
            <input class="input max-w-md font-mono" type="password" autocomplete="off" bind:value={chaves[f.codigo]}
              placeholder={f.tem_chave ? 'chave guardada (digite para trocar)' : f.chave_obrigatoria ? 'cole a chave' : 'opcional'} data-chave={f.codigo} />
            <button class="btn btn-sm" disabled={!!testando || (f.chave_obrigatoria && !f.tem_chave)} onclick={() => testar(f.codigo)}
              title={f.chave_obrigatoria && !f.tem_chave ? 'Grave a chave antes de testar' : 'Pede um pedaço de imagem ao fornecedor'}>
              {testando === f.codigo ? 'Testando…' : 'Testar'}</button>
            {#if f.tem_chave}<button class="btn btn-sm btn-fantasma" onclick={() => gravar(f.codigo)}>Apagar a chave</button>{/if}
          </div>
          {#if resultado[f.codigo]}
            <p class="mt-1 t-legenda {resultado[f.codigo].ok ? 'text-ok' : 'text-perigo'}" data-teste={f.codigo}>{resultado[f.codigo].texto}</p>
          {/if}
        </div>
      {/each}
      <div class="flex justify-end"><button class="btn btn-primario" onclick={() => gravar()} data-gravar-mapas>Gravar</button></div>
    </div>
  {/if}
</section>
