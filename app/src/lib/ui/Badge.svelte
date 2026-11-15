<script lang="ts">
  import type { Tom } from '../formato';
  let { texto, tom = 'cinza' }: { texto: string; tom?: Tom } = $props();
  const classes: Record<Tom, string> = {
    cinza: 'bg-superficie-2 text-texto-2 border-borda',
    azul: 'bg-acento-suave text-acento border-acento/20',
    verde: 'bg-ok-suave text-ok border-ok/20',
    amarelo: 'bg-alerta-suave text-alerta border-alerta/25',
    vermelho: 'bg-perigo-suave text-perigo border-perigo/20',
    roxo: 'bg-roxo-suave text-roxo border-roxo/20',
  };
</script>

<span class="inline-flex items-center rounded-[2px] border px-1.5 py-px text-[11px] font-medium whitespace-nowrap {classes[tom]}">{texto}</span>
