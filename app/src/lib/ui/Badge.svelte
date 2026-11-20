<script lang="ts">
  // A etiqueta de situação: uma das cinco cores (fase 6, F6-R01, `$lib/situacao`).
  import type { Tom } from '../formato';
  import { CLASSE_ETIQUETA } from '../situacao';
  let { texto, tom = 'cinza' }: { texto: string; tom?: Tom } = $props();
</script>

<span class="inline-flex items-center rounded-[2px] border px-1.5 py-px t-legenda font-medium whitespace-nowrap {CLASSE_ETIQUETA[tom]}" data-cor={tom}>{texto}</span>
