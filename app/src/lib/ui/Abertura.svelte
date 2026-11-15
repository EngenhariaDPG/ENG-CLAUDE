<script lang="ts">
  // Tela de abertura (2.5): enquanto o Eng Servidor liga o banco e prepara tudo. O Eng ERP usa a
  // mesma tela com o nome, o subtítulo, o ícone e a cor dele (ADR 0040).
  let {
    etapa = 'Ligando o Eng…',
    versao = '',
    detalhe = '',
    nome = 'Eng CRM',
    subtitulo = 'Clientes · Propostas · Prospecção',
    icone = '/icone.svg',
    cor = '#2fa4d9',
  }: { etapa?: string; versao?: string; detalhe?: string; nome?: string; subtitulo?: string; icone?: string; cor?: string } = $props();
</script>

<div class="flex h-full items-center justify-center bg-fundo p-6">
  <div class="flex w-full max-w-[760px] flex-wrap overflow-hidden rounded-[4px] border border-borda bg-[#1b1f24] text-[#e6e9ec]" role="status" aria-live="polite">
    <div class="abertura-grade relative hidden w-[280px] shrink-0 border-r border-[#343b43] sm:block" aria-hidden="true">
      <svg viewBox="0 0 300 440" class="h-full w-full">
        <g fill="none" stroke={cor} stroke-width="2" stroke-linejoin="round">
          <path class="abertura-traco" d="M150 110 L240 162 L240 266 L150 318 L60 266 L60 162 Z M60 162 L150 214 L240 162 M150 214 V318"></path>
        </g>
        <g fill="none" stroke="#5b646e" stroke-width="1" stroke-dasharray="5 5">
          <path d="M60 162 L150 110 M150 110 V60 M60 266 L20 290 M240 266 L280 290"></path>
        </g>
        <g fill="#7d8791" font-family="IBM Plex Mono, monospace" font-size="11">
          <text x="158" y="74">Z</text><text x="24" y="310">X</text><text x="266" y="310">Y</text>
        </g>
      </svg>
    </div>
    <div class="flex min-h-[360px] min-w-0 flex-1 flex-col gap-2 p-8">
      <div class="flex items-center gap-3">
        <img src={icone} alt="" class="h-10 w-10" />
        <div class="text-[32px] leading-none font-semibold">{nome}</div>
        {#if versao}<div class="ml-auto font-mono text-[12px] text-[#7d8791]">{versao}</div>{/if}
      </div>
      <div class="text-[14px] text-[#a9b2bb]">{subtitulo}</div>
      <div class="flex-1"></div>
      <div class="font-mono text-[12px] leading-relaxed text-[#e6e9ec]"><span style:color={cor}>›</span> {etapa}</div>
      {#if detalhe}<div class="text-[12px] text-[#7d8791]">{detalhe}</div>{/if}
      <div class="h-1 overflow-hidden rounded-[1px] bg-[#2f353c]"><div class="abertura-barra h-1 w-1/3" style:background={cor}></div></div>
    </div>
  </div>
</div>

<style>
  .abertura-grade {
    background-color: #20252b;
    background-image: linear-gradient(#2a3037 1px, transparent 1px), linear-gradient(90deg, #2a3037 1px, transparent 1px);
    background-size: 20px 20px;
  }
  .abertura-traco {
    stroke-dasharray: 900;
    stroke-dashoffset: 900;
    animation: desenhar 1.6s ease-out forwards;
  }
  .abertura-barra {
    animation: correr 1.4s ease-in-out infinite;
  }
  @keyframes desenhar {
    to {
      stroke-dashoffset: 0;
    }
  }
  @keyframes correr {
    from {
      transform: translateX(-100%);
    }
    to {
      transform: translateX(300%);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .abertura-traco {
      animation: none;
      stroke-dashoffset: 0;
    }
    .abertura-barra {
      animation: none;
    }
  }
</style>
