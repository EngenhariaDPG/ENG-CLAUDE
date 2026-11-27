// A leitura do código QR do pareamento (fase 8, F8-R07), dentro da própria página do Eng Campo.
//
// Por que aqui e não no plugin `barcode-scanner` do Tauri (1.0.1 a 1.0.3): no Galaxy M52 o plugin
// abria a câmera e voltava com o erro do Java "Attempt to invoke virtual method … on a null object
// reference", sem como ver o motivo. Agora a câmera abre pela página (`getUserMedia`, o mesmo do
// Chrome; o WebView do Android pede a permissão da câmera pelo Tauri/wry) e o código é lido em
// JavaScript: o `BarcodeDetector` do Chrome quando existe, senão o `jsQR` (Apache-2.0, sem rede).
// O mesmo código roda no navegador dos testes, com uma câmera falsa (`fase8.py`).

import jsQR from 'jsqr';

/** O maior lado do quadro que vai para o leitor (menor = mais rápido; o QR do ERP é grande na tela). */
const LADO_MAXIMO = 720;

/** Abre a câmera de trás. Os erros do navegador viram texto em português. */
export async function abrirCamera(): Promise<MediaStream> {
  if (!navigator.mediaDevices?.getUserMedia) {
    throw new Error('A câmera não está disponível neste aparelho: cole o texto do código');
  }
  try {
    return await navigator.mediaDevices.getUserMedia({
      audio: false,
      video: { facingMode: { ideal: 'environment' }, width: { ideal: 1280 }, height: { ideal: 720 } },
    });
  } catch (e) {
    const nome = e instanceof DOMException ? e.name : '';
    if (nome === 'NotAllowedError' || nome === 'SecurityError') {
      throw new Error('Sem permissão para a câmera: nas configurações do Android, em Aplicativos → Eng Campo → Permissões, permita a Câmera');
    }
    if (nome === 'NotFoundError' || nome === 'OverconstrainedError') throw new Error('Nenhuma câmera encontrada: cole o texto do código');
    if (nome === 'NotReadableError') throw new Error('A câmera está em uso por outro aplicativo: feche-o e tente de novo');
    throw e;
  }
}

/** Fecha a câmera (desliga a luz de "câmera em uso"). */
export function fecharCamera(s: MediaStream | null): void {
  s?.getTracks().forEach((t) => t.stop());
}

/** O detector de códigos do Chrome, quando o aparelho tem (não está nos tipos do TypeScript). */
interface Detector {
  detect(fonte: CanvasImageSource): Promise<{ rawValue: string }[]>;
}
let detector: Detector | null | undefined;
function detectorDoChrome(): Detector | null {
  if (detector !== undefined) return detector;
  const D = (globalThis as unknown as { BarcodeDetector?: new (o: { formats: string[] }) => Detector }).BarcodeDetector;
  try {
    detector = D ? new D({ formats: ['qr_code'] }) : null;
  } catch {
    detector = null;
  }
  return detector;
}

/**
 * Procura um código QR no quadro atual do vídeo; devolve o texto ou `null`. O `tela` é um canvas de
 * trabalho (reaproveitado a cada quadro).
 */
export async function lerQuadro(video: HTMLVideoElement, tela: HTMLCanvasElement): Promise<string | null> {
  const [w0, h0] = [video.videoWidth, video.videoHeight];
  if (!w0 || !h0) return null; // a câmera ainda não mandou o primeiro quadro
  const d = detectorDoChrome();
  if (d) {
    try {
      const achados = await d.detect(video);
      if (achados[0]?.rawValue) return achados[0].rawValue;
      return null;
    } catch {
      detector = null; // o detector falhou neste aparelho: segue com o jsQR
    }
  }
  const escala = Math.min(1, LADO_MAXIMO / Math.max(w0, h0));
  const [w, h] = [Math.round(w0 * escala), Math.round(h0 * escala)];
  tela.width = w;
  tela.height = h;
  const ctx = tela.getContext('2d', { willReadFrequently: true });
  if (!ctx) return null;
  ctx.drawImage(video, 0, 0, w, h);
  const r = jsQR(ctx.getImageData(0, 0, w, h).data, w, h, { inversionAttempts: 'attemptBoth' });
  return r?.data || null;
}
