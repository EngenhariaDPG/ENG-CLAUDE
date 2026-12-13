<script lang="ts">
  // O Raio-X da obra (fase 22, F22-R06), no jeito do Raio-X dos leads do CRM: o resumo, os pontos de atenção e as
  // perguntas para a próxima visita, em cima das evidências numeradas (cada uma com a fonte). Com a IA local, ela
  // escreve citando as evidências; sem a IA (ou se ela não responder), o ERP monta por regras e diz na tela.
  import { chamar, copiar, tratarErro } from '../../api';
  import type { RaioXObraGravado } from '../../gerado/api';
  import { dataHora } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let { obraId, nome }: { obraId: number; nome: string } = $props();

  let raio = $state<RaioXObraGravado | null>(null);
  let gerando = $state(false);
  let evidenciaAberta = $state<number | null>(null);

  /** O nome de cada fonte das evidências, para a tela. */
  const FONTE: Record<string, string> = {
    cadastro: 'cadastro', cno: 'CNO', satelite: 'satélite', ibge: 'IBGE', altitude: 'altitude', osm: 'OpenStreetMap',
    equipamentos: 'equipamentos', pendencias: 'pendências',
    // fase 23
    obrasgov: 'obras federais', diarios: 'diários oficiais', diario_jf: 'diário de Juiz de Fora',
  };

  $effect(() => {
    chamar('obra_raio_x', { obra_id: obraId }).then((r) => (raio = r ?? null), tratarErro);
  });

  async function gerar(ia: boolean) {
    gerando = true;
    try {
      raio = await chamar('obra_raio_x_gerar', { obra_id: obraId, ia });
    } catch (e) {
      tratarErro(e);
    }
    gerando = false;
  }

  /** O Raio-X em texto, para colar no WhatsApp ou no e-mail (F22-R06, item 5). */
  function texto(): string {
    if (!raio) return '';
    const r = raio.dados;
    const l = [`RAIO-X DA OBRA — ${nome}`, `(${dataHora(raio.gerado_em)}, ${raio.origem === 'ia' ? 'com IA' : 'por regras'})`, '', r.resumo];
    if (r.atencao.length) l.push('', 'ATENÇÃO', ...r.atencao.map((a) => `• ${a}`));
    if (r.perguntas.length) l.push('', 'PERGUNTAS PARA A PRÓXIMA VISITA', ...r.perguntas.map((p, i) => `${i + 1}. ${p}`));
    l.push('', 'EVIDÊNCIAS', ...r.evidencias.map((e) => `E${e.numero} [${FONTE[e.fonte] ?? e.fonte}] ${e.fato}`));
    return l.join('\n');
  }

  /** Quebra o texto nas citações [E3], para cada uma virar um botão que destaca a evidência. */
  function partes(t: string): (string | number)[] {
    return t.split(/\[E(\d+)\]/).map((p, i) => (i % 2 ? Number(p) : p));
  }
</script>

{#snippet comCitacoes(t: string)}
  {#each partes(t) as p, i (i)}
    {#if typeof p === 'number'}<button class="mx-0.5 rounded-[2px] bg-superficie-2 px-1 font-mono t-legenda hover:bg-acento-suave"
        onclick={() => (evidenciaAberta = p)} title="Ver a evidência">E{p}</button>{:else}{p}{/if}
  {/each}
{/snippet}

<section class="card" data-raio-x-obra>
  <div class="card-titulo flex flex-wrap items-center gap-2">
    <Icone nome="raiox" tamanho={15} /> Raio-X da obra
    {#if raio}
      <Badge texto={raio.origem === 'ia' ? 'com IA' : 'por regras'} tom={raio.origem === 'ia' ? 'azul' : 'cinza'} />
      <span class="font-normal text-texto-3">{dataHora(raio.gerado_em)}</span>
    {/if}
    <span class="ml-auto flex gap-1.5">
      {#if raio}<button class="btn btn-sm btn-fantasma" onclick={() => copiar(texto())} title="Copiar o Raio-X em texto"><Icone nome="copiar" tamanho={12} />Copiar</button>{/if}
      <button class="btn btn-sm" disabled={gerando} onclick={() => gerar(false)} data-raio-x-regras title="Só dados e regras, na hora">Sem a IA</button>
      <button class="btn btn-sm btn-primario" disabled={gerando} onclick={() => gerar(true)} data-raio-x-ia title="A IA local escreve em cima das evidências">
        {gerando ? 'Gerando…' : raio ? 'Gerar de novo com a IA' : 'Gerar com a IA'}
      </button>
    </span>
  </div>

  {#if !raio}
    <p class="px-4 py-3 t-texto text-texto-3">Ainda sem Raio-X. Ele junta o cadastro, o CNO, as fotos de satélite com as datas, os dados públicos do lugar, os equipamentos e as pendências em evidências numeradas, e diz o que pede atenção e o que perguntar na próxima visita.</p>
  {:else}
    {@const r = raio.dados}
    <div class="space-y-4 p-4 t-texto">
      {#if r.aviso}<p class="rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 t-legenda text-alerta" data-aviso-raio-x>{r.aviso}</p>{/if}
      <p class="leading-relaxed">{@render comCitacoes(r.resumo)}</p>
      {#if r.atencao.length}
        <div>
          <div class="rotulo">Atenção</div>
          <ul class="list-disc space-y-1 pl-5 t-legenda">{#each r.atencao as a, i (i)}<li>{@render comCitacoes(a)}</li>{/each}</ul>
        </div>
      {/if}
      {#if r.perguntas.length}
        <div>
          <div class="rotulo">Perguntas para a próxima visita</div>
          <ol class="list-decimal space-y-1 pl-5 t-legenda">{#each r.perguntas as p, i (i)}<li>{@render comCitacoes(p)}</li>{/each}</ol>
        </div>
      {/if}
      <div>
        <div class="rotulo">Evidências <span class="font-normal text-texto-3">({r.evidencias.length})</span></div>
        <ul class="space-y-1">
          {#each r.evidencias as e (e.numero)}
            <li class="t-legenda {evidenciaAberta === e.numero ? 'rounded-[2px] bg-acento-suave px-1' : ''}" data-evidencia={e.numero}>
              <span class="font-mono text-texto-3">E{e.numero}</span>
              <span class="text-texto-3">{FONTE[e.fonte] ?? e.fonte}:</span> {e.fato}
            </li>
          {/each}
        </ul>
      </div>
    </div>
  {/if}
</section>
