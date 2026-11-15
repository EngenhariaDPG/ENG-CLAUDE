<script lang="ts">
  // Roteiro de ligação (ADR 0035): abertura pronta, por que ligar, perguntas, objeções comuns e o
  // histórico; o resultado se registra em um clique (e fecha a tarefa da agenda, se veio dela).
  import { abrirLink, chamar, executar, tratarErro } from '$lib/api';
  import { hojeISO, somarDias, telefone } from '$lib/formato';
  import type { RoteiroLigacao } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Modal from '$lib/ui/Modal.svelte';

  let { aberto = $bindable(false), leadId, tarefaId = null, onfeito }:
    { aberto?: boolean; leadId: number; tarefaId?: number | null; onfeito?: () => void } = $props();

  let r = $state<RoteiroLigacao | null>(null);
  let notas = $state('');
  let retornarEm = $state('');
  let feitas = $state<boolean[]>([]);
  let objecao = $state<number | null>(null);
  let gravando = $state(false);

  async function carregar() {
    r = null;
    try {
      r = await chamar('lead_roteiro', { id: leadId });
      feitas = r.perguntas.map(() => false);
      notas = '';
      retornarEm = somarDias(hojeISO(), 2);
      objecao = null;
    } catch (e) {
      tratarErro(e);
      aberto = false;
    }
  }
  $effect(() => {
    if (aberto && leadId) carregar();
  });

  const RESULTADOS: [string, string, string][] = [
    ['sem_resposta', 'Não atendeu', 'btn'],
    ['retornar', 'Pediu retorno', 'btn'],
    ['interessado', 'Interessado', 'btn btn-ok'],
    ['sem_interesse', 'Sem interesse', 'btn'],
    ['nao_contatar', 'Não ligar mais', 'btn btn-perigo'],
  ];

  async function registrar(resultado: string, rotulo: string) {
    if (!r) return;
    gravando = true;
    const ok = await executar('lead_registrar_contato', {
      id: r.lead_id,
      dados: {
        canal: 'ligacao', resultado, descricao: notas.trim() || null,
        retornar_em: resultado === 'retornar' ? retornarEm || null : null,
      },
    }, `Ligação registrada: ${rotulo.toLowerCase()}`);
    if (ok && tarefaId) {
      await executar('tarefa_concluir', { id: tarefaId, resultado: `Ligação: ${rotulo.toLowerCase()}${notas.trim() ? ` — ${notas.trim()}` : ''}` });
    }
    gravando = false;
    if (ok) {
      aberto = false;
      onfeito?.();
    }
  }
</script>

<Modal bind:aberto titulo="Roteiro de ligação" largura="max-w-3xl">
  {#if !r}
    <p class="text-[13px] text-texto-3">Carregando…</p>
  {:else}
    <div class="mb-3 flex flex-wrap items-center gap-3">
      <div class="mr-auto">
        <div class="text-[15px] font-semibold">{r.nome}</div>
        <div class="text-[12px] text-texto-3">{r.decisor ?? 'decisor não identificado'}{r.cidade ? ` · ${r.cidade}` : ''}{r.servico ? ` · ${r.servico}` : ''}{r.persona ? ` · persona: ${r.persona}` : ''}</div>
      </div>
      {#if r.telefone}<button class="btn btn-primario" onclick={() => r?.telefone && abrirLink(`tel:${r.telefone}`)}>Ligar {telefone(r.telefone)}</button>{:else}<span class="text-[12px] text-alerta">Sem telefone: valide os contatos do lead.</span>{/if}
    </div>
    <div class="grid gap-3 md:grid-cols-2">
      <div class="flex flex-col gap-3">
        <div>
          <div class="rotulo">Abertura</div>
          <p class="rounded-[2px] bg-superficie-2 px-3 py-2 text-[13px] leading-relaxed">{r.abertura}</p>
        </div>
        {#if r.motivos.length}
          <div>
            <div class="rotulo">Por que ligar</div>
            <ul class="list-disc pl-5 text-[13px]">{#each r.motivos as m (m)}<li>{m}</li>{/each}</ul>
          </div>
        {/if}
        <div>
          <div class="rotulo">Perguntas</div>
          {#if r.perguntas.length}
            {#each r.perguntas as p, i (i)}
              <label class="flex items-start gap-2 py-0.5 text-[13px]"><input type="checkbox" class="mt-1" bind:checked={feitas[i]} /><span class={feitas[i] ? 'text-texto-3 line-through' : ''}>{p}</span></label>
            {/each}
          {:else}
            <p class="text-[12px] text-texto-3">{r.sem_raio_x ? 'Sem Raio-X ainda: ' : ''}pergunte quem decide, quando vence o laudo/inspeção e quantos equipamentos (ou qual área) são.</p>
          {/if}
        </div>
      </div>
      <div class="flex flex-col gap-3">
        <div>
          <div class="rotulo">Se disserem…</div>
          <div class="flex flex-col gap-1">
            {#each r.objecoes as o, i (o.rotulo)}
              <button type="button" class="rounded-[2px] border border-borda px-3 py-1.5 text-left text-[13px] hover:border-acento/40 {objecao === i ? 'border-acento bg-acento-suave' : ''}" onclick={() => (objecao = objecao === i ? null : i)}>
                <b>{o.rotulo}</b>
                {#if objecao === i}<div class="mt-1 text-texto-2">{o.resposta}</div>{/if}
              </button>
            {/each}
          </div>
        </div>
        {#if r.historico.length}
          <div>
            <div class="rotulo">Histórico</div>
            <ul class="text-[12px] text-texto-2">{#each r.historico as h, i (i)}<li>{h}</li>{/each}</ul>
          </div>
        {/if}
      </div>
    </div>
    <div class="mt-3 grade-form">
      <Campo rotulo="O que ficou da conversa" classe="inteiro"><textarea class="input" rows="2" bind:value={notas} placeholder="quem atendeu, quando vence, quantos equipamentos…"></textarea></Campo>
      <Campo rotulo="Retornar em (se pediu retorno)"><input class="input" type="date" bind:value={retornarEm} /></Campo>
    </div>
  {/if}
  {#snippet rodape()}
    <div class="flex w-full flex-wrap items-center gap-2">
      <span class="mr-auto text-[12px] text-texto-3">Resultado em um clique:</span>
      {#each RESULTADOS as [k, rot, cls] (k)}
        <button class={cls} disabled={!r || gravando} onclick={() => registrar(k, rot)}>{rot}</button>
      {/each}
    </div>
  {/snippet}
</Modal>
