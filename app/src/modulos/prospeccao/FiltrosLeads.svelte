<script lang="ts" module>
  // Os filtros a mais da lista de leads da campanha (além da etapa, do texto e da validação).
  export type FiltrosAvancados = {
    ufs: string[];
    cidade: string;
    portes: string[];
    nota_min: string;
    nota_max: string;
    contato: string;
    com_site: string;
    respondeu: string;
    ultimo_resultado: string;
    tema: string;
    servico_id: string;
    raio_x: string;
    pesquisa_dias: string;
    cnae: string;
    urgente: boolean;
  };

  export const filtrosVazios = (): FiltrosAvancados => ({
    ufs: [], cidade: '', portes: [], nota_min: '', nota_max: '', contato: '', com_site: '', respondeu: '', ultimo_resultado: '',
    tema: '', servico_id: '', raio_x: '', pesquisa_dias: '', cnae: '', urgente: false,
  });

  const sn = (v: string) => (v === 'sim' ? true : v === 'nao' ? false : null);
  const num = (v: string) => (v.trim() === '' || isNaN(Number(v)) ? null : Number(v));

  /** Os filtros no formato do `FiltroLead` (vazio vira null). */
  export function paraConsulta(a: FiltrosAvancados) {
    return {
      ufs: a.ufs.length ? a.ufs : null,
      cidade: a.cidade.trim() || null,
      portes: a.portes.length ? a.portes : null,
      nota_min: num(a.nota_min),
      nota_max: num(a.nota_max),
      contato: a.contato || null,
      com_site: sn(a.com_site),
      respondeu: sn(a.respondeu),
      ultimo_resultado: a.ultimo_resultado || null,
      tema: a.tema || null,
      servico_id: num(a.servico_id),
      raio_x: a.raio_x || null,
      pesquisa_dias: num(a.pesquisa_dias),
      cnae: a.cnae.trim() || null,
      urgente: a.urgente ? true : null,
    };
  }

  /** Quantos filtros estão em uso. */
  export function emUso(a: FiltrosAvancados): number {
    return Object.values(paraConsulta(a)).filter((v) => v !== null).length;
  }
</script>

<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar } from '$lib/api';
  import { PORTES, RESULTADOS_CONTATO, UFS, entradas } from '$lib/formato';
  import type { Servico } from '$lib/tipos';

  let { valor = $bindable(), onmudou }: { valor: FiltrosAvancados; onmudou: () => void } = $props();

  let temas = $state<{ codigo: string; rotulo: string }[]>([]);
  let servicos = $state<Servico[]>([]);
  onMount(() => {
    chamar('raio_x_temas').then((t) => (temas = t)).catch(() => {});
    chamar('servico_listar').then((s) => (servicos = s)).catch(() => {});
  });

  let timer: ReturnType<typeof setTimeout> | undefined;
  const mudou = () => { clearTimeout(timer); timer = setTimeout(onmudou, 250); };
  function alternar(lista: string[], x: string): string[] {
    return lista.includes(x) ? lista.filter((y) => y !== x) : [...lista, x];
  }
</script>

<div class="grid gap-x-4 gap-y-2 border-b border-borda bg-superficie-2 px-3 py-3 text-[12px] sm:grid-cols-2 lg:grid-cols-4">
  <label class="flex flex-col gap-1">
    <span class="text-texto-3">UF</span>
    <input class="input uppercase" value={valor.ufs.join(', ')} placeholder="ex.: MG, RJ"
      oninput={(e) => { valor.ufs = (e.currentTarget as HTMLInputElement).value.toUpperCase().split(/[^A-Z]+/).filter((u) => UFS.includes(u)); mudou(); }} />
  </label>
  <label class="flex flex-col gap-1">
    <span class="text-texto-3">Cidade</span>
    <input class="input" bind:value={valor.cidade} oninput={mudou} placeholder="parte do nome" />
    <span class="mt-1 text-texto-3">CNAE começa com</span>
    <input class="input font-mono" bind:value={valor.cnae} oninput={mudou} placeholder="ex.: 4322" />
  </label>
  <div class="flex flex-col gap-1">
    <span class="text-texto-3">Porte</span>
    {#each entradas(PORTES) as [k, v] (k)}
      <label class="flex items-center gap-1.5"><input type="checkbox" checked={valor.portes.includes(k)} onchange={() => { valor.portes = alternar(valor.portes, k); onmudou(); }} />{v}</label>
    {/each}
  </div>
  <div class="flex flex-col gap-1">
    <span class="text-texto-3">Nota</span>
    <div class="flex items-center gap-1">
      <input class="input w-16" type="number" min="0" max="100" bind:value={valor.nota_min} oninput={mudou} placeholder="de" />
      <span>a</span>
      <input class="input w-16" type="number" min="0" max="100" bind:value={valor.nota_max} oninput={mudou} placeholder="até" />
    </div>
    <span class="mt-1 text-texto-3">Pesquisados há mais de</span>
    <div class="flex items-center gap-1"><input class="input w-16" type="number" min="0" bind:value={valor.pesquisa_dias} oninput={mudou} /> dias</div>
  </div>
  <label class="flex flex-col gap-1">
    <span class="text-texto-3">Tem contato</span>
    <select class="input" bind:value={valor.contato} onchange={onmudou}>
      <option value="">tanto faz</option>
      <option value="whatsapp">com WhatsApp</option>
      <option value="email">com e-mail</option>
      <option value="telefone">com telefone</option>
      <option value="nenhum">sem nenhum contato</option>
    </select>
  </label>
  <label class="flex flex-col gap-1">
    <span class="text-texto-3">Site</span>
    <select class="input" bind:value={valor.com_site} onchange={onmudou}>
      <option value="">tanto faz</option><option value="sim">com site</option><option value="nao">sem site</option>
    </select>
  </label>
  <label class="flex flex-col gap-1">
    <span class="text-texto-3">Raio-X</span>
    <select class="input" bind:value={valor.raio_x} onchange={onmudou}>
      <option value="">tanto faz</option>
      <option value="com">com Raio-X</option>
      <option value="sem">sem Raio-X</option>
      <option value="falhou">alguma fonte falhou</option>
    </select>
  </label>
  <label class="flex flex-col gap-1">
    <span class="text-texto-3">Necessidade no Raio-X</span>
    <select class="input" bind:value={valor.tema} onchange={onmudou}>
      <option value="">qualquer</option>
      {#each temas as t (t.codigo)}<option value={t.codigo}>{t.rotulo}</option>{/each}
    </select>
  </label>
  <label class="flex flex-col gap-1">
    <span class="text-texto-3">Serviço indicado</span>
    <select class="input" bind:value={valor.servico_id} onchange={onmudou}>
      <option value="">qualquer</option>
      {#each servicos as s (s.id)}<option value={String(s.id)}>{s.nome}</option>{/each}
    </select>
  </label>
  <label class="flex flex-col gap-1">
    <span class="text-texto-3">Respondeu</span>
    <select class="input" bind:value={valor.respondeu} onchange={onmudou}>
      <option value="">tanto faz</option><option value="sim">respondeu</option><option value="nao">não respondeu</option>
    </select>
  </label>
  <label class="flex flex-col gap-1">
    <span class="text-texto-3">Último contato</span>
    <select class="input" bind:value={valor.ultimo_resultado} onchange={onmudou}>
      <option value="">qualquer</option>
      {#each entradas(RESULTADOS_CONTATO) as [k, v] (k)}<option value={k}>{v}</option>{/each}
    </select>
  </label>
  <label class="flex items-center gap-1.5 self-end pb-1">
    <input type="checkbox" bind:checked={valor.urgente} onchange={onmudou} /> Só os que estão na frente da fila
  </label>
</div>
