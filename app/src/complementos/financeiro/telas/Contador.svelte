<script lang="ts">
  // O pacote do mês para o contador: as receitas e despesas da competência, o movimento das contas
  // (dizendo o que o extrato comprovou), os impostos apurados com a memória do cálculo, o DRE e as
  // notas anexadas — numa pasta em Documentos\Eng ERP\Pacote do contador e num .zip para mandar.
  import type { Pacote } from '../gerado/api';
  import { mesExtenso } from '$lib/formato';
  import { diaUm, mesPassado } from '../comum';
  import { executar, mostrarArquivo } from '../contexto';

  let mes = $state(mesPassado());
  let pacote = $state<Pacote | null>(null);
  let gerando = $state(false);

  async function gerar() {
    gerando = true;
    pacote = await executar('fin_pacote_contador', { mes: diaUm(mes) }, 'Pacote gerado');
    gerando = false;
  }
</script>

<section class="card px-4 py-4">
  <p class="text-[13px] text-texto-2">
    Junta tudo o que o contador pede no fim do mês: as notas emitidas e as contas pagas da competência, o que entrou e saiu dos bancos,
    os impostos estimados com o cálculo, o DRE e os PDFs das notas anexadas. As planilhas abrem direto no Excel.
  </p>
  <div class="mt-3 flex flex-wrap items-end gap-3">
    <label class="flex flex-col gap-1 text-[12px] text-texto-2">Competência<input class="input w-44" type="month" bind:value={mes} /></label>
    <button class="btn btn-primario" disabled={gerando} onclick={gerar}>{gerando ? 'Gerando…' : `Gerar o pacote de ${mesExtenso(mes)}`}</button>
  </div>
</section>
{#if pacote}
  <section class="card px-4 py-4 text-[13px]">
    <div class="rotulo">Pronto</div>
    <p class="mt-1 break-all"><b>{pacote.zip}</b></p>
    <ul class="mt-2 list-disc pl-5 text-[12px] text-texto-2">{#each pacote.arquivos as a (a)}<li>{a}</li>{/each}</ul>
    <div class="mt-3 flex gap-2">
      <button class="btn btn-primario" onclick={() => mostrarArquivo(pacote!.zip)}>Mostrar o .zip na pasta</button>
      <button class="btn" onclick={() => mostrarArquivo(pacote!.pasta)}>Abrir a pasta do mês</button>
    </div>
  </section>
{/if}
