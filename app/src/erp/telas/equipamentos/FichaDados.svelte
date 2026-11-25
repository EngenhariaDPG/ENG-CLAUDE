<script lang="ts">
  // A aba Dados da ficha do equipamento (F8-R01 e F8-R09): a locadora, o tipo, como chamar, o
  // fabricante, o modelo, a série, a capacidade e os campos próprios do tipo (texto, número, data ou
  // escolha, criados em Configurações → Inspeções). Grava pelo botão; trocar o tipo troca os campos.
  import { chamar, tratarErro } from '../../api';
  import type { DadosEquipamento, EquipamentoCompleto, TipoEquipamento } from '../../gerado/api';
  import { paraErro } from '$lib/canal';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import EscolherCliente from '../../ui/criar/EscolherCliente.svelte';

  let { e, onsalvo }: { e: EquipamentoCompleto; onsalvo: (r: EquipamentoCompleto) => void } = $props();
  let dados = $state<DadosEquipamento>(structuredClone($state.snapshot(e.dados)));
  let tipos = $state<TipoEquipamento[]>([]);
  let erros = $state<Record<string, string>>({});
  $effect(() => {
    chamar('equipamento_tipo_listar', {}).then((l) => (tipos = l), tratarErro);
  });
  const tipo = $derived(tipos.find((t) => t.id === dados.tipo_id) ?? e.tipo);
  const mudou = $derived(JSON.stringify(dados) !== JSON.stringify(e.dados));

  /** O valor de um campo próprio (vazio = sem valor). */
  function mudarCampo(id: string, valor: string) {
    const c = { ...dados.campos };
    if (valor.trim()) c[id] = valor;
    else delete c[id];
    dados.campos = c;
  }

  async function gravar() {
    erros = {};
    try {
      const r = await chamar('equipamento_salvar', { id: e.resumo.id, dados });
      dados = structuredClone($state.snapshot(r.dados));
      onsalvo(r);
      toast.ok('Ficha gravada');
    } catch (err) {
      const x = paraErro(err);
      if (x.campo) erros = { [x.campo]: x.message };
      toast.erro(x.message);
    }
  }
</script>

<div class="t-cartao space-y-4" data-ficha-equipamento>
  <div class="grade-form">
    <EscolherCliente bind:valor={dados.parceiro_id} erro={erros.parceiro_id} />
    <Campo rotulo="Tipo" erro={erros.tipo_id}>
      <select class="input" bind:value={dados.tipo_id}>
        {#each tipos as t (t.id)}<option value={t.id}>{t.dados.nome}</option>{/each}
      </select>
    </Campo>
    <Campo rotulo="Como chamar" obrigatorio erro={erros.identificacao}><input class="input" bind:value={dados.identificacao} maxlength="120" /></Campo>
    <Campo rotulo="Fabricante"><input class="input" bind:value={dados.fabricante} maxlength="120" /></Campo>
    <Campo rotulo="Modelo"><input class="input" bind:value={dados.modelo} maxlength="120" /></Campo>
    <Campo rotulo="Número de série"><input class="input" bind:value={dados.numero_serie} maxlength="80" /></Campo>
    <Campo rotulo="Capacidade" dica="Ex.: 1.500 kg ou 20 pessoas"><input class="input" bind:value={dados.capacidade} maxlength="80" /></Campo>
    {#each tipo.dados.campos as c (c.id)}
      <Campo rotulo={c.rotulo} erro={erros.campos}>
        {#if c.tipo === 'escolha'}
          <select class="input" value={dados.campos[c.id] ?? ''} onchange={(ev) => mudarCampo(c.id, ev.currentTarget.value)}>
            <option value="">—</option>
            {#each c.opcoes as o (o)}<option value={o}>{o}</option>{/each}
          </select>
        {:else}
          <input class="input" type={c.tipo === 'data' ? 'date' : 'text'} inputmode={c.tipo === 'numero' ? 'decimal' : undefined}
            value={dados.campos[c.id] ?? ''} oninput={(ev) => mudarCampo(c.id, ev.currentTarget.value)} />
        {/if}
      </Campo>
    {/each}
    <Campo rotulo="Observações" classe="inteiro"><textarea class="input min-h-20" bind:value={dados.observacoes}></textarea></Campo>
  </div>
  <div class="flex justify-end gap-2">
    <button class="btn" disabled={!mudou} onclick={() => (dados = structuredClone($state.snapshot(e.dados)))}>Desfazer</button>
    <button class="btn btn-primario" disabled={!mudou} onclick={gravar}>Gravar a ficha</button>
  </div>
</div>
