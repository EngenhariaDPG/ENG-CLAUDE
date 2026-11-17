<script lang="ts">
  // O que está ligado (2.35): cada função que depende de algo de fora (IA, e-mail, Google, Maps,
  // bases, PNCP, backup), se está funcionando, o que se perde sem ela e onde ligar.
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import type { FuncaoLigada } from '$lib/tipos';
  import Carregando from '$lib/ui/Carregando.svelte';

  let funcoes = $state<FuncaoLigada[] | null>(null);
  let mexendo = $state(false);

  async function carregar() {
    try {
      funcoes = await chamar('sistema_ligado');
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  async function retomarFila() {
    mexendo = true;
    if (await executar('fila_pausar', { pausada: false }, 'Fila retomada')) await carregar();
    mexendo = false;
  }
  // 2.42: as Configurações mostram uma página por vez, então "Ajustar" abre a página da função
  function irPara(secao: string) {
    ir(`/config?secao=${secao}`);
  }

  const COR: Record<string, string> = { ligado: 'bg-ok', atencao: 'bg-alerta', desligado: 'bg-perigo' };
  const ROTULO: Record<string, string> = { ligado: 'ligado', atencao: 'atenção', desligado: 'desligado' };
  const areas = $derived([...new Set((funcoes ?? []).map((f) => f.area))]);
  const conta = (e: string) => (funcoes ?? []).filter((f) => f.estado === e).length;
</script>

<section class="card mb-4" id="ligado">
  <div class="card-titulo">
    <span>O que está ligado</span>
    {#if funcoes}
      <span class="flex gap-3 font-normal text-[12px]">
        <span><span class="mr-1 inline-block h-2 w-2 rounded-full bg-ok"></span>{conta('ligado')} ligadas</span>
        {#if conta('atencao')}<span><span class="mr-1 inline-block h-2 w-2 rounded-full bg-alerta"></span>{conta('atencao')} pedem atenção</span>{/if}
        {#if conta('desligado')}<span><span class="mr-1 inline-block h-2 w-2 rounded-full bg-perigo"></span>{conta('desligado')} desligadas</span>{/if}
        <button class="link" onclick={carregar}>atualizar</button>
      </span>
    {/if}
  </div>
  {#if !funcoes}
    <Carregando />
  {:else}
    <div class="grid gap-x-6 px-4 py-2 lg:grid-cols-2">
      {#each areas as area (area)}
        <div class="py-1">
          <div class="py-1 text-[11px] font-medium tracking-wide text-texto-3 uppercase">{area}</div>
          {#each funcoes.filter((f) => f.area === area) as f (f.id)}
            <div class="flex items-start gap-2.5 border-t border-borda py-2 text-[13px] first-of-type:border-t-0">
              <span class="mt-1.5 inline-block h-2 w-2 shrink-0 rounded-full {COR[f.estado]}" title={ROTULO[f.estado]}></span>
              <div class="min-w-0 flex-1">
                <div><span class="font-medium">{f.nome}</span> <span class="text-texto-2">— {f.texto}</span></div>
                {#if f.sem_isso}<div class="text-[12px] text-texto-3">Sem isso: {f.sem_isso}</div>{/if}
              </div>
              {#if f.id === 'fila' && f.estado !== 'ligado' && f.texto.startsWith('Pausada')}
                <button class="btn btn-sm btn-primario shrink-0" disabled={mexendo} onclick={retomarFila}>Retomar a fila</button>
              {:else if f.id === 'licitacoes' && f.estado !== 'ligado'}
                <a class="btn btn-sm shrink-0" href="#/licitacoes">Abrir</a>
              {:else if f.secao && f.estado !== 'ligado'}
                <button class="btn btn-sm shrink-0" onclick={() => irPara(f.secao!)}>Ajustar</button>
              {/if}
            </div>
          {/each}
        </div>
      {/each}
    </div>
  {/if}
</section>
