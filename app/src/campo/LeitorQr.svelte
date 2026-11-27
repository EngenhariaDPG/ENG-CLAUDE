<script lang="ts">
  // A tela da câmera do pareamento (F8-R07): o vídeo da câmera de trás em tela cheia, a moldura e o
  // Cancelar. Lê alguns quadros por segundo (`leitorQr.ts`) até achar um código; ao achar, fecha a
  // câmera e chama `onlido`. Erro (sem permissão, sem câmera) → `onerro`, com o texto em português.
  import { onMount } from 'svelte';
  import { abrirCamera, fecharCamera, lerQuadro } from './leitorQr';

  let { onlido, oncancelar, onerro }: { onlido: (texto: string) => void; oncancelar: () => void; onerro: (e: unknown) => void } = $props();

  let video: HTMLVideoElement;
  const tela = document.createElement('canvas');
  let camera: MediaStream | null = null;
  let ativo = true;
  let abrindo = $state(true);

  /** Um quadro a cada 250 ms; para quando acha o código ou a tela fecha. */
  async function procurar() {
    while (ativo) {
      const t = await lerQuadro(video, tela).catch(() => null);
      if (!ativo) return;
      if (t) {
        ativo = false;
        fecharCamera(camera);
        onlido(t);
        return;
      }
      await new Promise((r) => setTimeout(r, 250));
    }
  }

  onMount(() => {
    (async () => {
      try {
        camera = await abrirCamera();
        if (!ativo) return fecharCamera(camera); // cancelaram enquanto abria
        video.srcObject = camera;
        await video.play();
        abrindo = false;
        procurar();
      } catch (e) {
        ativo = false;
        fecharCamera(camera);
        onerro(e);
      }
    })();
    // ao sair da tela (lido, cancelado ou erro), a câmera sempre desliga
    return () => {
      ativo = false;
      fecharCamera(camera);
    };
  });
</script>

<div class="fixed inset-0 z-50 bg-black" data-leitura-qr>
  <!-- `muted` e `playsinline`: o Android só toca o vídeo sem toque na tela assim -->
  <video bind:this={video} class="absolute inset-0 h-full w-full object-cover" muted playsinline></video>
  <div class="absolute inset-0 flex flex-col items-center justify-between p-6">
    <p class="rounded bg-black/70 px-3 py-2 text-center text-white">
      {abrindo ? 'Abrindo a câmera…' : 'Aponte para o código QR do Eng ERP'}
    </p>
    <div class="aspect-square w-3/4 max-w-xs rounded-lg border-4 border-white/90 shadow-[0_0_0_2px_rgba(0,0,0,0.5)]"></div>
    <button class="btn min-h-12 w-full max-w-xs justify-center bg-black/70 text-white"
      onclick={() => { ativo = false; fecharCamera(camera); oncancelar(); }} data-cancelar-leitura>Cancelar</button>
  </div>
</div>
