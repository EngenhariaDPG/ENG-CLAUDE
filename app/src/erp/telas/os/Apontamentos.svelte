<script lang="ts">
  // As horas trabalhadas e os materiais usados. O custo (da hora, congelado no dia, e do material)
  // é só para você: não sai no relatório. Escolher o custo da hora preenche o "quem".
  import type { Apontamento, CustoHora, Material } from '../../gerado/api';
  import { moeda } from '$lib/formato';

  let {
    horas = $bindable(),
    materiais = $bindable(),
    custos,
    editavel,
  }: { horas: Apontamento[]; materiais: Material[]; custos: CustoHora[]; editavel: boolean } = $props();

  const novaHora = (): Apontamento => ({ data: null, quem: '', custo_hora_id: null, horas: '1', valor_hora: null, descricao: null });
  const novoMaterial = (): Material => ({ descricao: '', quantidade: '1', unidade: 'un', custo_unitario: null });
  /** Escolheu o custo da hora: o valor congela ao gravar (no servidor); o "quem" vem do nome. */
  function escolherCusto(h: Apontamento, v: string) {
    h.custo_hora_id = v ? Number(v) : null;
    h.valor_hora = null;
    const c = custos.find((x) => x.id === h.custo_hora_id);
    if (c && !h.quem) h.quem = c.dados.nome;
  }
</script>

<div class="px-4 pt-3 pb-1 text-[12px] font-medium text-texto-2">Horas</div>
<div class="overflow-x-auto">
  <table class="tabela">
    <thead><tr><th class="w-36">Dia</th><th>Quem</th><th class="w-44">Custo da hora</th><th class="w-20 text-right">Horas</th><th>O que fez</th>{#if editavel}<th class="w-8"></th>{/if}</tr></thead>
    <tbody>
      {#each horas as h, i (i)}
        <tr>
          <td><input class="input" type="date" disabled={!editavel} value={h.data ?? ''} onchange={(e) => (h.data = e.currentTarget.value || null)} aria-label="Dia" /></td>
          <td><input class="input" disabled={!editavel} bind:value={h.quem} aria-label="Quem" /></td>
          <td>
            <select class="input" disabled={!editavel} value={h.custo_hora_id ? String(h.custo_hora_id) : ''} onchange={(e) => escolherCusto(h, e.currentTarget.value)} aria-label="Custo da hora">
              <option value="">—</option>
              {#each custos as c (c.id)}<option value={String(c.id)}>{c.dados.nome} ({moeda(c.valor_hora)})</option>{/each}
            </select>
          </td>
          <td><input class="input num" inputmode="decimal" disabled={!editavel} bind:value={h.horas} aria-label="Horas" /></td>
          <td><input class="input" disabled={!editavel} value={h.descricao ?? ''} oninput={(e) => (h.descricao = e.currentTarget.value || null)} aria-label="O que fez" /></td>
          {#if editavel}<td><button type="button" class="btn btn-fantasma btn-sm" title="Tirar" onclick={() => horas.splice(i, 1)}>×</button></td>{/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>
{#if editavel}<div class="px-4 py-2"><button type="button" class="btn btn-sm" onclick={() => horas.push(novaHora())}>+ Horas</button></div>{/if}

<div class="border-t border-borda px-4 pt-3 pb-1 text-[12px] font-medium text-texto-2">Materiais</div>
<div class="overflow-x-auto">
  <table class="tabela">
    <thead><tr><th>Material</th><th class="w-24 text-right">Qtd.</th><th class="w-24">Unidade</th><th class="w-32 text-right">Custo un.</th>{#if editavel}<th class="w-8"></th>{/if}</tr></thead>
    <tbody>
      {#each materiais as m, i (i)}
        <tr>
          <td><input class="input" disabled={!editavel} bind:value={m.descricao} aria-label="Material" /></td>
          <td><input class="input num" inputmode="decimal" disabled={!editavel} bind:value={m.quantidade} aria-label="Quantidade do material" /></td>
          <td><input class="input" disabled={!editavel} value={m.unidade ?? ''} oninput={(e) => (m.unidade = e.currentTarget.value || null)} aria-label="Unidade do material" /></td>
          <td><input class="input num" inputmode="decimal" disabled={!editavel} value={m.custo_unitario ?? ''} oninput={(e) => (m.custo_unitario = e.currentTarget.value || null)} aria-label="Custo do material" /></td>
          {#if editavel}<td><button type="button" class="btn btn-fantasma btn-sm" title="Tirar" onclick={() => materiais.splice(i, 1)}>×</button></td>{/if}
        </tr>
      {/each}
    </tbody>
  </table>
</div>
{#if editavel}<div class="px-4 py-2"><button type="button" class="btn btn-sm" onclick={() => materiais.push(novoMaterial())}>+ Material</button></div>{/if}
