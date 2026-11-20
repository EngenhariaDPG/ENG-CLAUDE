<script lang="ts">
  let { rotulo, valor, detalhe = '', tom = 'normal', onclick }:
    { rotulo: string; valor: string; detalhe?: string; tom?: 'normal' | 'perigo' | 'ok' | 'alerta'; onclick?: () => void } = $props();
</script>

<button class="card flex flex-col items-start gap-0.5 px-4 py-3 text-left {onclick ? 'cursor-pointer hover:border-acento/40' : 'cursor-default'}" {onclick}>
  <span class="t-legenda font-medium tracking-[0.1em] text-texto-3 uppercase">{rotulo}</span>
  <span class="font-mono t-pagina font-medium tabular-nums {tom === 'perigo' ? 'text-perigo' : tom === 'ok' ? 'text-ok' : tom === 'alerta' ? 'text-alerta' : 'text-texto'}">{valor}</span>
  {#if detalhe}<span class="t-legenda text-texto-3">{detalhe}</span>{/if}
</button>
