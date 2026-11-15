<script lang="ts">
  // A resposta do cliente: o aceite (qual opção, quem, quando, por onde) ou a recusa (o motivo). As
  // regras ficam no servidor (`aceite::conferir_aceite`); aqui só o formulário.
  import { chamar } from '../../api';
  import type { CanalAceite, MotivoRecusa, OrcamentoCompleto } from '../../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { hojeISO, moeda } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import { CANAIS, MOTIVOS } from './comum';

  let {
    aberto = $bindable(false),
    tipo,
    o,
    onfeito,
  }: { aberto?: boolean; tipo: 'aceite' | 'recusa'; o: OrcamentoCompleto; onfeito: (o: OrcamentoCompleto) => void } = $props();

  let opcao = $state(0);
  let por = $state('');
  let em = $state(hojeISO());
  let canal = $state<CanalAceite>('assinatura');
  let referencia = $state('');
  let motivo = $state<MotivoRecusa>('preco');
  let obs = $state('');

  $effect(() => {
    if (!aberto) return;
    // começa na opção recomendada e no contato que recebeu a proposta
    opcao = Math.max(0, o.dados.opcoes.findIndex((x) => x.recomendada));
    form.limpar();
  });

  const form = new Formulario(async () => {
    const r =
      tipo === 'aceite'
        ? await chamar('orcamento_aceitar', { id: o.id, aceite: { opcao, por, em, canal, referencia: referencia || null, obs: obs || null, valor: null } })
        : await chamar('orcamento_recusar', { id: o.id, recusa: { motivo, obs: obs || null, em } });
    toast.ok(tipo === 'aceite' ? 'Aceite registrado' : 'Recusa registrada');
    aberto = false;
    onfeito(r);
  });
</script>

<FormModal bind:aberto titulo={tipo === 'aceite' ? 'O cliente aceitou' : 'O cliente recusou'} {form} rotulo={tipo === 'aceite' ? 'Registrar o aceite' : 'Registrar a recusa'} tom={tipo === 'aceite' ? 'ok' : 'perigo'}>
  {#if tipo === 'aceite'}
    {#if o.dados.opcoes.length > 1}
      <Campo rotulo="Qual opção" classe="inteiro">
        <select class="input" bind:value={opcao}>
          {#each o.dados.opcoes as x, i (i)}<option value={i}>{x.nome} — {moeda(o.totais[i]?.preco)}</option>{/each}
        </select>
      </Campo>
    {/if}
    <Campo rotulo="Quem aceitou" obrigatorio erro={form.de('por', 'Quem aceitou pelo cliente?')}><input class="input" bind:value={por} /></Campo>
    <Campo rotulo="Quando" erro={form.de('em', 'Entre a data do orçamento e hoje')}><input class="input" type="date" bind:value={em} /></Campo>
    <Campo rotulo="Por onde"><select class="input" bind:value={canal}>{#each Object.entries(CANAIS) as [v, r] (v)}<option value={v}>{r}</option>{/each}</select></Campo>
    <Campo rotulo="Nº do pedido ou referência"><input class="input" bind:value={referencia} /></Campo>
  {:else}
    <Campo rotulo="Motivo"><select class="input" bind:value={motivo}>{#each Object.entries(MOTIVOS) as [v, r] (v)}<option value={v}>{r}</option>{/each}</select></Campo>
    <Campo rotulo="Quando" erro={form.de('em', 'Não pode ser no futuro')}><input class="input" type="date" bind:value={em} /></Campo>
  {/if}
  <Campo rotulo="Observação" classe="inteiro"><textarea class="input" rows="2" bind:value={obs}></textarea></Campo>
</FormModal>
