<script lang="ts">
  import { chamar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { decimalParaInput, paraDecimal, TIPOS_MOTIVO } from '$lib/formato';
  import type { Hipotese, Motivo, Segmento, Servico } from '$lib/tipos';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import Campo from '$lib/ui/Campo.svelte';

  let { aberto = $bindable(false), hipotese = null, onsalvo }: { aberto?: boolean; hipotese?: Hipotese | null; onsalvo?: (h: Hipotese) => void } = $props();

  let servicos = $state<Servico[]>([]);
  let segmentos = $state<Segmento[]>([]);
  let motivos = $state<Motivo[]>([]);
  let d = $state({ nome: '', servico_id: '', segmento_id: '', ticket: '', motivos: [] as number[], notas: '' });

  $effect(() => {
    if (aberto) {
      form.limpar();
      Promise.all([
        chamar('servico_listar'),
        chamar('segmento_listar'),
        chamar('motivo_listar'),
      ])
        .then(([s, g, m]) => {
          servicos = s;
          segmentos = g;
          motivos = m;
        })
        .catch(tratarErro);
      d = hipotese
        ? { nome: hipotese.nome, servico_id: String(hipotese.servico_id), segmento_id: String(hipotese.segmento_id), ticket: decimalParaInput(hipotese.ticket),
            motivos: hipotese.motivos.map((m) => m.id), notas: hipotese.notas ?? '' }
        : { nome: '', servico_id: '', segmento_id: '', ticket: '', motivos: [], notas: '' };
    }
  });

  // motivos ligados ao serviço escolhido aparecem primeiro
  const ordenados = $derived(
    [...motivos].sort((a, b) => {
      const s = Number(d.servico_id);
      const la = a.servicos.includes(s) ? 0 : 1;
      const lb = b.servicos.includes(s) ? 0 : 1;
      return la - lb || b.forca - a.forca;
    }),
  );

  function escolherServico() {
    const s = Number(d.servico_id);
    if (!hipotese && !d.motivos.length) d.motivos = motivos.filter((m) => m.servicos.includes(s)).map((m) => m.id);
  }

  const form = new Formulario(async () => {
    const h = await chamar('hipotese_salvar', {
      id: hipotese?.id ?? null,
      dados: {
        nome: d.nome || null,
        servico_id: d.servico_id ? Number(d.servico_id) : null,
        segmento_id: d.segmento_id ? Number(d.segmento_id) : null,
        ticket: paraDecimal(d.ticket),
        motivos: d.motivos,
        notas: d.notas || null,
      },
    });
    toast.ok(hipotese ? 'Hipótese salva' : `Hipótese ${h.codigo} criada`);
    aberto = false;
    onsalvo?.(h);
  });
</script>

<FormModal bind:aberto titulo={hipotese ? `Editar ${hipotese.codigo}` : 'Nova hipótese'} largura="max-w-2xl" {form} classe="">
  <p class="mb-3 text-[12px] text-texto-2">Hipótese = “este serviço vende para este segmento, por estes motivos”. O Eng calcula o tamanho, o potencial e a prioridade; o piloto confirma.</p>
  <div class="grade-form">
    <Campo rotulo="Serviço" obrigatorio erro={form.de('servico_id', 'Obrigatório')}>
      <select class="input" bind:value={d.servico_id} onchange={escolherServico}>
        <option value="">Escolha…</option>
        {#each servicos as s (s.id)}<option value={String(s.id)}>{s.nome}</option>{/each}
      </select>
    </Campo>
    <Campo rotulo="Segmento" obrigatorio erro={form.de('segmento_id', 'Obrigatório')}
      dica={segmentos.length ? undefined : 'Crie segmentos em Resultados → Segmentos'}>
      <select class="input" bind:value={d.segmento_id}>
        <option value="">Escolha…</option>
        {#each segmentos as s (s.id)}<option value={String(s.id)}>{s.nome}</option>{/each}
      </select>
    </Campo>
    <Campo rotulo="Nome (opcional)" dica="Padrão: serviço para segmento"><input class="input" bind:value={d.nome} /></Campo>
    <Campo rotulo="Ticket (R$)" dica="Valor típico de uma venda; vazio = preço base do serviço"><input class="input" bind:value={d.ticket} inputmode="decimal" /></Campo>
    <div class="inteiro">
      <span class="rotulo">Motivos de compra</span>
      <div class="max-h-56 space-y-1 overflow-y-auto rounded-[2px] border border-borda p-2">
        {#each ordenados as m (m.id)}
          <label class="flex items-start gap-2 text-[12px]">
            <input type="checkbox" class="mt-0.5" checked={d.motivos.includes(m.id)}
              onchange={() => (d.motivos = d.motivos.includes(m.id) ? d.motivos.filter((x) => x !== m.id) : [...d.motivos, m.id])} />
            <span><b class="tabular-nums">{m.forca}</b> · {m.descricao} <span class="text-texto-3">({TIPOS_MOTIVO[m.tipo]}{m.referencia ? ' · ' + m.referencia : ''})</span></span>
          </label>
        {:else}<p class="text-[12px] text-texto-3">Nenhum motivo cadastrado.</p>{/each}
      </div>
    </div>
    <Campo rotulo="Notas" classe="inteiro"><textarea class="input" rows="2" bind:value={d.notas}></textarea></Campo>
  </div>
</FormModal>
