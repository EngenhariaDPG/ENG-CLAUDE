<script lang="ts">
  // Dar baixa (receber ou pagar): a conta, o dia, quanto abate (vazio = o saldo inteiro), juros,
  // multa e desconto, e a forma. As regras (não passar do saldo, data não futura) ficam no complemento.
  import type { Conta, TituloCompleto } from '../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { hojeISO, moeda } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import { FORMAS } from '../comum';
  import { chamar, contexto, tratar } from '../contexto';

  let { aberto = $bindable(false), t, onfeito }: { aberto?: boolean; t: TituloCompleto; onfeito: (t: TituloCompleto) => void } = $props();

  let contas = $state<Conta[]>([]);
  let conta = $state('');
  let data = $state(hojeISO());
  let valor = $state('');
  let juros = $state('0');
  let multa = $state('0');
  let desconto = $state('0');
  let forma = $state('pix');
  let obs = $state('');

  $effect(() => {
    if (!aberto) return;
    form.limpar();
    data = hojeISO();
    valor = t.saldo;
    juros = multa = desconto = '0';
    obs = '';
    chamar('fin_contas')
      .then((c) => {
        contas = c;
        conta = c[0] ? String(c[0].id) : '';
      })
      .catch((e) => contexto().tratarErro(e));
  });
  const entra = $derived(Number(valor || 0) + Number(juros || 0) + Number(multa || 0));

  const form = new Formulario(async () => {
    const r = await chamar('fin_baixar', {
      id: t.titulo.id,
      baixa: { conta_id: conta ? Number(conta) : null, data, valor: valor || null, juros, multa, desconto, forma: forma as 'pix', obs: obs || null },
    });
    contexto().ok(r.titulo.status === 'pago' ? 'Quitado' : 'Baixa parcial registrada');
    aberto = false;
    onfeito(r);
  }, tratar);
</script>

<FormModal bind:aberto titulo={t.titulo.tipo === 'receber' ? 'Receber' : 'Pagar'} {form} rotulo="Dar baixa" tom="ok">
  <Campo rotulo="Conta" erro={form.de('conta_id', 'Cadastre uma conta antes')}>
    <select class="input" bind:value={conta}>{#each contas as c (c.id)}<option value={String(c.id)}>{c.nome}</option>{/each}</select>
  </Campo>
  <Campo rotulo="Dia" erro={form.de('data', 'Não pode ser no futuro')}><input class="input" type="date" bind:value={data} /></Campo>
  <Campo rotulo="Abate do título" dica={`Falta ${moeda(t.saldo)}`} erro={form.de('valor', 'Passa do saldo: o a mais é juros ou multa')}><input class="input num" inputmode="decimal" bind:value={valor} /></Campo>
  <Campo rotulo="Desconto"><input class="input num" inputmode="decimal" bind:value={desconto} /></Campo>
  <Campo rotulo="Juros"><input class="input num" inputmode="decimal" bind:value={juros} /></Campo>
  <Campo rotulo="Multa"><input class="input num" inputmode="decimal" bind:value={multa} /></Campo>
  <Campo rotulo="Forma"><select class="input" bind:value={forma}>{#each FORMAS as [v, r] (v)}<option value={v}>{r}</option>{/each}</select></Campo>
  <div class="self-end pb-2 text-[13px] text-texto-2">{t.titulo.tipo === 'receber' ? 'Entra' : 'Sai'}: <b class="num">{moeda(entra)}</b></div>
  <Campo rotulo="Observação" classe="inteiro"><input class="input" bind:value={obs} /></Campo>
</FormModal>
