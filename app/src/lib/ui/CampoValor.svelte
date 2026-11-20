<script lang="ts">
  // Campo de valor em reais: aceita "1.234,56", devolve decimal "1234.56" (ou null).
  import { decimalParaInput, paraDecimal } from '../formato';

  let {
    valor = $bindable<string | null>(null),
    casas = 2,
    prefixo = 'R$',
    erro = false,
    id = undefined,
    placeholder = '0,00',
    desligado = false,
  }: {
    valor?: string | null;
    casas?: number;
    prefixo?: string;
    erro?: boolean;
    id?: string;
    placeholder?: string;
    /** só leitura (2.43: o desconto da proposta enviada) */
    desligado?: boolean;
  } = $props();

  let texto = $state(decimalParaInput(valor, casas));
  let focado = $state(false);

  $effect(() => {
    // valor mudou por fora (ex.: escolheu serviço) e o campo não está em edição
    if (!focado) texto = decimalParaInput(valor, casas);
  });

  function digitar(e: Event) {
    texto = (e.target as HTMLInputElement).value;
    valor = paraDecimal(texto);
  }
</script>

<div class="relative">
  {#if prefixo}<span class="pointer-events-none absolute top-1/2 left-2.5 -translate-y-1/2 t-legenda text-texto-3">{prefixo}</span>{/if}
  <input {id} class="input num {prefixo ? 'pl-8' : ''} {erro ? 'input-erro' : ''}" inputmode="decimal" {placeholder} disabled={desligado}
    value={texto} oninput={digitar}
    onfocus={() => (focado = true)}
    onblur={() => { focado = false; texto = decimalParaInput(valor, casas); }} />
</div>
