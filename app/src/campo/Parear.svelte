<script lang="ts">
  // O pareamento com o Eng ERP (fase 8; 1.0.3: o "conectando" e o erro fixo): ler o código QR do ERP
  // (Configurações → Eng Campo) ou colar o texto dele. Fase 13 (F13-R01): no primeiro uso, "Começar sem o
  // computador" libera tudo sem parear; ao parear, o celular manda sozinho o que foi feito antes (F13-R03).
  // Fase 15 (F15-R01): depois de parear, volta à tela inicial (ou vai a "Para enviar", que sincroniza).
  import { toast } from '$lib/toast.svelte';
  import LeitorQr from './LeitorQr.svelte';
  import { textoDoErro } from './nativo';
  import { aEnviar, campo, comecarSemComputador, lerQr, parear } from './nucleo.svelte';
  import { inicio, ir } from './navegacao.svelte';
  import { sincronizarAgora } from './sincronia';

  let textoQr = $state('');
  let ocupado = $state(false);
  /** a tela da câmera do QR está aberta (`LeitorQr.svelte`) */
  let lendoQr = $state(false);
  /** "conectando" enquanto o celular chama o ERP (até 20 s) e o erro fixo, com o que conferir */
  let pareando = $state<{ tipo: 'conectando' | 'erro'; texto: string; url: string } | null>(null);
  let comeco = $state({ empresa: '', rt_nome: '', rt_crea: '' });

  /** O código lido pela câmera: fica à vista no campo do texto (e serve para o "Tentar de novo"). */
  function lido(t: string) {
    lendoQr = false;
    textoQr = t;
    confirmar(t);
  }
  async function confirmar(t: string) {
    let url = '';
    try {
      url = lerQr(t).url;
    } catch (e) {
      pareando = { tipo: 'erro', texto: textoDoErro(e), url: '' };
      return;
    }
    ocupado = true;
    pareando = { tipo: 'conectando', texto: `Código lido. Conectando ao Eng ERP em ${url}…`, url };
    try {
      await parear(t);
      pareando = null;
      toast.ok(`Pareado: ${campo.dados?.equipamentos.length ?? 0} equipamento(s) no celular`);
      await inicio();
      // F13-R03: o que foi feito antes vai para o ERP já, sem esperar o toque
      if (aEnviar()) {
        ir({ nome: 'fila' });
        await sincronizarAgora();
      }
    } catch (e) {
      pareando = { tipo: 'erro', texto: textoDoErro(e), url };
    } finally {
      ocupado = false;
    }
  }
  async function comecar() {
    try {
      await comecarSemComputador($state.snapshot(comeco));
      toast.ok('Pronto: tudo fica no celular até parear com o Eng ERP');
      await inicio();
    } catch (e) {
      toast.erro(textoDoErro(e));
    }
  }
</script>

<section class="space-y-3" data-parear>
  <h1 class="t-pagina font-semibold">Parear com o Eng ERP</h1>
  <p class="t-texto text-texto-2">No computador, abra o Eng ERP em Configurações → Eng Campo, ligue o servidor de campo e leia o código QR.</p>
  <button class="btn btn-primario min-h-12 w-full justify-center" onclick={() => { pareando = null; lendoQr = true; }} disabled={ocupado} data-ler-qr>Ler o código QR</button>
  <textarea class="input w-full font-mono t-legenda" rows="3" placeholder="Ou cole aqui o texto do código" bind:value={textoQr} data-texto-qr></textarea>
  <button class="btn min-h-11 w-full justify-center" disabled={!textoQr.trim() || ocupado} onclick={() => confirmar(textoQr)} data-parear-texto>Parear com o texto</button>
  {#if pareando?.tipo === 'conectando'}
    <p class="t-cartao t-texto" role="status" data-pareando>{pareando.texto} <span class="text-texto-3">(até 20 segundos)</span></p>
  {:else if pareando?.tipo === 'erro'}
    <!-- o erro fica na tela (não some), com o que conferir: quase sempre é a rede ou o firewall do Windows -->
    <div class="t-cartao space-y-2 border-perigo" role="alert" data-erro-pareamento>
      <p class="t-texto font-medium text-perigo">{pareando.texto}</p>
      {#if pareando.url}
        <ul class="list-disc space-y-1 pl-5 t-legenda text-texto-2">
          <li>O celular no mesmo Wi-Fi do computador (não nos dados móveis).</li>
          <li>No computador: o Eng ERP aberto, em Configurações → Eng Campo, com o servidor de campo ligado.</li>
          <li>Firewall do Windows: permita o Eng ERP. Se a rede do escritório estiver como "Pública", mude para "Privada".</li>
          <li>Teste: abra <span class="font-mono">{pareando.url}/campo/dados</span> no navegador do celular. Se aparecer "Celular não pareado…", a rede está boa.</li>
        </ul>
        <button class="btn min-h-11 w-full justify-center" disabled={ocupado} onclick={() => confirmar(textoQr)} data-tentar-de-novo>Tentar de novo</button>
      {/if}
    </div>
  {/if}
  {#if !campo.dados}
    <!-- F13-R01: o primeiro uso sem o computador; os dados vão para o relatório em PDF do celular -->
    <div class="t-cartao space-y-2" data-sem-computador>
      <h2 class="font-semibold">Ainda sem o computador?</h2>
      <p class="t-legenda text-texto-2">Comece a inspecionar agora. Tudo fica no celular e vai para o Eng ERP quando você parear.</p>
      <input class="input w-full" bind:value={comeco.empresa} placeholder="Nome da empresa (opcional)" data-inicio-empresa />
      <input class="input w-full" bind:value={comeco.rt_nome} placeholder="Responsável técnico (opcional)" data-inicio-rt />
      <input class="input w-full" bind:value={comeco.rt_crea} placeholder="CREA (opcional)" data-inicio-crea />
      <button class="btn min-h-12 w-full justify-center" onclick={comecar} data-comecar-sem-computador>Começar sem o computador</button>
    </div>
  {/if}
</section>
{#if lendoQr}
  <LeitorQr onlido={lido} oncancelar={() => (lendoQr = false)} onerro={(e) => { lendoQr = false; pareando = { tipo: 'erro', texto: textoDoErro(e), url: '' }; }} />
{/if}
