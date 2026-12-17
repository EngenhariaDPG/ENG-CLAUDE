<script lang="ts">
  // Os campos do perfil das empresas da base da Receita (fase 25, F25-R02), iguais na campanha nova e na lista da
  // base: contato, idade (de / até), capital social (a faixa da configuração preenche o mínimo e o máximo),
  // estabelecimentos (de / até), natureza jurídica, bairros e o começo do CEP.
  import Campo from '$lib/ui/Campo.svelte';
  import { rotuloDaFaixa } from '$lib/faixas';
  import type { Faixa } from '$lib/tipos';
  import { NATUREZAS, aplicarFaixaDeCapital, type Perfil } from './perfil';

  let { perfil = $bindable(), faixas = [] }: { perfil: Perfil; faixas?: Faixa[] } = $props();

  function alternarNatureza(n: string) {
    perfil.naturezas = perfil.naturezas.includes(n) ? perfil.naturezas.filter((x) => x !== n) : [...perfil.naturezas, n];
  }
</script>

<div class="grade-form" data-perfil-empresas>
  <Campo rotulo="Contato na Receita">
    <select class="input" bind:value={perfil.contato}>
      <option value="">Não exigir</option>
      <option value="qualquer">Telefone ou e-mail</option>
      <option value="telefone">Com telefone</option>
      <option value="celular">Com celular (WhatsApp provável)</option>
      <option value="email">Com e-mail</option>
    </select>
  </Campo>
  <Campo rotulo="Abertas há (anos)" dica="de / até; vazio = qualquer idade">
    <div class="flex items-center gap-1.5">
      <input class="input w-20" type="number" min="0" bind:value={perfil.idade_min} placeholder="de" aria-label="Abertas há pelo menos (anos)" data-idade-min />
      <input class="input w-20" type="number" min="0" bind:value={perfil.idade_max} placeholder="até" aria-label="Abertas há no máximo (anos)" data-idade-max />
    </div>
  </Campo>
  <Campo rotulo="Capital social (R$)" dica="a faixa preenche o mínimo e o máximo">
    <div class="flex flex-wrap items-center gap-1.5">
      <select class="input w-56" aria-label="Faixa de capital social" value=""
        onchange={(e) => { if (e.currentTarget.value !== '') perfil = aplicarFaixaDeCapital(perfil, faixas, Number(e.currentTarget.value)); e.currentTarget.value = ''; }} data-faixa-capital>
        <option value="">Escolher uma faixa…</option>
        {#each faixas as _, i (i)}<option value={String(i)}>{rotuloDaFaixa(faixas, i, '', 'R$ ')}</option>{/each}
      </select>
      <input class="input w-28" inputmode="decimal" bind:value={perfil.capital_min} placeholder="mínimo" aria-label="Capital social mínimo" data-capital-min />
      <input class="input w-28" inputmode="decimal" bind:value={perfil.capital_max} placeholder="máximo" aria-label="Capital social máximo" data-capital-max />
    </div>
  </Campo>
  <Campo rotulo="Estabelecimentos da empresa" dica="matriz e filiais na base; de / até">
    <div class="flex items-center gap-1.5">
      <input class="input w-20" type="number" min="1" bind:value={perfil.estab_min} placeholder="de" aria-label="Estabelecimentos, pelo menos" data-estab-min />
      <input class="input w-20" type="number" min="1" bind:value={perfil.estab_max} placeholder="até" aria-label="Estabelecimentos, no máximo" data-estab-max />
    </div>
  </Campo>
  <Campo rotulo="Bairros" dica="separados por vírgula; qualquer um serve">
    <input class="input" bind:value={perfil.bairros} placeholder="ex.: Centro, Benfica" data-bairros />
  </Campo>
  <Campo rotulo="CEP começa com">
    <input class="input w-32" inputmode="numeric" maxlength="9" bind:value={perfil.cep} placeholder="ex.: 36010" data-cep />
  </Campo>
  <div class="inteiro">
    <div class="rotulo">Natureza jurídica <span class="font-normal text-texto-3">(nenhuma marcada = todas)</span></div>
    <div class="mt-1 grid gap-1.5 t-texto sm:grid-cols-2" data-naturezas>
      {#each NATUREZAS as [k, v] (k)}
        <label class="flex items-center gap-2"><input type="checkbox" checked={perfil.naturezas.includes(k)} onchange={() => alternarNatureza(k)} /> {v}</label>
      {/each}
    </div>
  </div>
</div>
