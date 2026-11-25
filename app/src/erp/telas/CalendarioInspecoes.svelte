<script lang="ts">
  // O calendário das inspeções (fase 8 do acabamento, F8-R03): o mês em semanas, com as inspeções de
  // cada dia agrupadas por obra, nas cores de situação — vermelho atrasada (aparece hoje, com a data
  // do prazo), amarelo dentro do aviso, azul depois, verde feita. Um clique abre a ficha do equipamento.
  // (O calendário no estilo do Mitra é o F8-R10, proposto para depois.)
  import { chamar, tratarErro } from '../api';
  import type { EventoAgenda } from '../gerado/api';
  import { data as dataBr, hojeISO } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { CLASSE_ETIQUETA, CLASSE_PONTO } from '$lib/situacao';
  import { SITUACAO } from './equipamentos/comum';

  /** A data local em AAAA-MM-DD. */
  const iso = (d: Date) => `${d.getFullYear()}-${String(d.getMonth() + 1).padStart(2, '0')}-${String(d.getDate()).padStart(2, '0')}`;
  const hoje = hojeISO();
  let mes = $state(new Date(Number(hoje.slice(0, 4)), Number(hoje.slice(5, 7)) - 1, 1));
  let eventos = $state<EventoAgenda[]>([]);

  /** Os dias da grade: do domingo antes do dia 1 ao sábado depois do último (5 ou 6 semanas). */
  const dias = $derived.by(() => {
    const ini = new Date(mes);
    ini.setDate(1 - ini.getDay());
    const fim = new Date(mes.getFullYear(), mes.getMonth() + 1, 0);
    fim.setDate(fim.getDate() + (6 - fim.getDay()));
    const l: Date[] = [];
    for (const d = new Date(ini); d <= fim; d.setDate(d.getDate() + 1)) l.push(new Date(d));
    return l;
  });
  $effect(() => {
    const [de, ate] = [iso(dias[0]), iso(dias[dias.length - 1])];
    chamar('inspecao_agenda', { de, ate }).then((l) => (eventos = l), tratarErro);
  });

  /** Os eventos do dia, agrupados por obra (a ordem do servidor já é dia, obra, equipamento). */
  function doDia(d: Date): [string, EventoAgenda[]][] {
    const grupos = new Map<string, EventoAgenda[]>();
    for (const e of eventos.filter((x) => x.data === iso(d))) grupos.set(e.obra_nome, [...(grupos.get(e.obra_nome) ?? []), e]);
    return [...grupos];
  }
  /** Baixa o calendário em iCalendar (.ics): o Mitra, o Google Agenda e o Outlook importam (F8-R10). */
  async function baixarIcs() {
    try {
      const texto = await chamar('inspecao_ics', {});
      const a = document.createElement('a');
      a.href = URL.createObjectURL(new Blob([texto], { type: 'text/calendar' }));
      a.download = 'inspecoes.ics';
      a.click();
      URL.revokeObjectURL(a.href);
    } catch (e) {
      tratarErro(e);
    }
  }
  const mover = (n: number) => (mes = new Date(mes.getFullYear(), mes.getMonth() + n, 1));
  const titulo = $derived(mes.toLocaleDateString('pt-BR', { month: 'long', year: 'numeric' }));
</script>

<div class="w-full space-y-3 px-6 py-5" data-calendario>
  <div class="flex flex-wrap items-center justify-between gap-3">
    <div>
      <h1 class="t-pagina font-semibold first-letter:uppercase">{titulo}</h1>
      <p class="t-legenda text-texto-3">As inspeções dos equipamentos em obra. Um clique abre o equipamento.</p>
    </div>
    <div class="flex items-center gap-2">
      <button class="btn" onclick={() => mover(-1)} aria-label="Mês anterior">‹</button>
      <button class="btn" onclick={() => (mes = new Date(Number(hoje.slice(0, 4)), Number(hoje.slice(5, 7)) - 1, 1))}>Hoje</button>
      <button class="btn" onclick={() => mover(1)} aria-label="Próximo mês">›</button>
      <button class="btn" onclick={baixarIcs} title="Para o Mitra, o Google Agenda ou o Outlook">Baixar o calendário (.ics)</button>
    </div>
  </div>
  <div class="flex flex-wrap gap-3 t-legenda text-texto-2">
    {#each Object.entries(SITUACAO) as [id, [rotulo, cor]] (id)}<span class="flex items-center gap-1"><span class="h-2 w-2 rounded-full {CLASSE_PONTO[cor]}"></span>{rotulo}</span>{/each}
  </div>
  <div class="grid grid-cols-7 border-t border-l border-borda">
    {#each ['dom', 'seg', 'ter', 'qua', 'qui', 'sex', 'sáb'] as n (n)}<div class="border-r border-b border-borda bg-superficie-2 px-2 py-1 t-legenda text-texto-3">{n}</div>{/each}
    {#each dias as d (iso(d))}
      <div class="min-h-28 border-r border-b border-borda p-1" class:opacity-50={d.getMonth() !== mes.getMonth()} data-dia={iso(d)}>
        <div class="mb-1 t-legenda" class:font-bold={iso(d) === hoje} class:text-acento={iso(d) === hoje}>{d.getDate()}</div>
        {#each doDia(d) as [obra, lista] (obra)}
          <div class="mb-1">
            <p class="truncate t-legenda text-texto-3" title={obra}>{obra}</p>
            {#each lista as e (`${e.equipamento_id}-${e.situacao}-${e.inspecao_id}`)}
              <button class="mb-0.5 block w-full truncate rounded-[2px] border px-1 text-left t-legenda {CLASSE_ETIQUETA[SITUACAO[e.situacao][1]]}"
                title="{e.identificacao} · {e.parceiro_nome}{e.situacao === 'atrasada' ? ` · prazo ${dataBr(e.prazo)}` : ''}"
                data-evento={e.situacao} onclick={() => ir(`/equipamentos/${e.equipamento_id}`)}>{e.identificacao}</button>
            {/each}
          </div>
        {/each}
      </div>
    {/each}
  </div>
</div>
