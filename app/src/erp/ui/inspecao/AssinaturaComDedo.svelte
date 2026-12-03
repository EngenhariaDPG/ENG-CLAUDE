<script lang="ts">
  // A assinatura com o dedo na tela (fase 11, F11-R05): o quadro de desenho, o nome e o cargo de quem assina. O
  // desenho vira PNG (fundo branco) e é guardado como as fotos (no cofre do ERP ou no aparelho, pelo
  // `ServicoInspecao`). Nenhum CPF. "Limpar" apaga o desenho para assinar de novo.
  import type { FotoInspecao } from '../../gerado/api';
  import { toast } from '$lib/toast.svelte';
  import type { ServicoInspecao } from './servico';

  let { assinatura = $bindable(), servico, imagens = $bindable({}) }: {
    assinatura: AssinaturaTela;
    servico: ServicoInspecao;
    /** os desenhos já vistos: sha256 → endereço data: */
    imagens?: Record<string, string>;
  } = $props();

  let quadro = $state<HTMLCanvasElement | null>(null);
  let desenhou = $state(false);
  let guardando = $state(false);
  let ultimo: { x: number; y: number } | null = null;

  /** O ponto do dedo no quadro (o canvas tem o dobro de pixels para o traço sair liso). */
  function ponto(e: PointerEvent) {
    const r = quadro!.getBoundingClientRect();
    return { x: ((e.clientX - r.left) / r.width) * quadro!.width, y: ((e.clientY - r.top) / r.height) * quadro!.height };
  }
  function comecar(e: PointerEvent) {
    if (!quadro) return;
    quadro.setPointerCapture(e.pointerId);
    ultimo = ponto(e);
  }
  function tracar(e: PointerEvent) {
    const ctx = quadro?.getContext('2d');
    if (!ultimo || !ctx) return;
    const p = ponto(e);
    ctx.strokeStyle = '#111827';
    ctx.lineWidth = 5;
    ctx.lineCap = 'round';
    ctx.lineJoin = 'round';
    ctx.beginPath();
    ctx.moveTo(ultimo.x, ultimo.y);
    ctx.lineTo(p.x, p.y);
    ctx.stroke();
    ultimo = p;
    desenhou = true;
  }
  const parar = () => (ultimo = null);
  function limpar() {
    quadro?.getContext('2d')?.clearRect(0, 0, quadro.width, quadro.height);
    desenhou = false;
    assinatura.imagem = null;
  }
  /** Guarda o desenho como PNG (o nome é obrigatório: o relatório mostra quem assinou). */
  async function guardar() {
    if (!quadro || !desenhou) return;
    if (!assinatura.nome.trim()) return toast.erro('Escreva o nome de quem assinou');
    guardando = true;
    try {
      // o desenho sobre o fundo branco (o papel do relatório): sem a transparência, todo leitor de PDF mostra igual
      const branco = document.createElement('canvas');
      [branco.width, branco.height] = [quadro.width, quadro.height];
      const ctx = branco.getContext('2d')!;
      ctx.fillStyle = '#ffffff';
      ctx.fillRect(0, 0, branco.width, branco.height);
      ctx.drawImage(quadro, 0, 0);
      const conteudo = branco.toDataURL('image/png');
      const f = await servico.guardarFoto('assinatura.png', conteudo);
      imagens[f.sha256] = conteudo;
      assinatura.imagem = f;
    } catch (e) {
      toast.erro(e instanceof Error ? e.message : String(e));
    } finally {
      guardando = false;
    }
  }
</script>

<script module lang="ts">
  import type { FotoInspecao as Foto } from '../../gerado/api';
  /** A assinatura enquanto a tela trabalha (o desenho vazio até guardar). */
  export interface AssinaturaTela {
    papel: string;
    obrigatoria: boolean;
    nome: string;
    cargo: string | null;
    imagem: Foto | null;
  }

</script>

<div class="t-cartao space-y-2" data-assinatura={assinatura.papel} data-assinada={assinatura.imagem ? 'sim' : 'nao'}>
  <p class="font-medium">{assinatura.papel}{#if assinatura.obrigatoria}<span class="text-perigo"> *</span>{/if}</p>
  <div class="grid gap-2 sm:grid-cols-2">
    <input class="input min-h-11" bind:value={assinatura.nome} maxlength="120" placeholder="Nome de quem assina" aria-label="Nome de quem assina" />
    <input class="input min-h-11" value={assinatura.cargo ?? ''} oninput={(e) => (assinatura.cargo = e.currentTarget.value || null)} maxlength="80"
      placeholder="Cargo ou registro (opcional)" aria-label="Cargo" />
  </div>
  {#if assinatura.imagem && imagens[assinatura.imagem.sha256]}
    <img class="h-24 w-full rounded-[2px] border border-borda bg-white object-contain" src={imagens[assinatura.imagem.sha256]} alt="Assinatura de {assinatura.nome}" />
    <button class="btn min-h-11" onclick={limpar}>Assinar de novo</button>
  {:else}
    <canvas bind:this={quadro} width="800" height="240" class="h-32 w-full touch-none rounded-[2px] border border-dashed border-borda bg-white"
      aria-label="Quadro da assinatura" onpointerdown={comecar} onpointermove={tracar} onpointerup={parar} onpointerleave={parar}></canvas>
    <div class="flex gap-2">
      <button class="btn min-h-11" onclick={limpar} disabled={!desenhou}>Limpar</button>
      <button class="btn min-h-11 flex-1 justify-center" onclick={guardar} disabled={!desenhou || guardando} data-guardar-assinatura>
        {guardando ? 'Guardando…' : 'Guardar a assinatura'}
      </button>
    </div>
  {/if}
</div>
