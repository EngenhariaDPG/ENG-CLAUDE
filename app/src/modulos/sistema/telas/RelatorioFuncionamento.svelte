<script lang="ts">
  // Relatório de funcionamento (fase 26, F26-R01): o Eng CRM confere o programa, as bases guardadas, os cruzamentos
  // entre elas, o uso real das fontes nos Raio-X e, se você marcar, testa cada fonte na internet agora. O resultado
  // fica na tela e num arquivo de texto (.md) na pasta de diagnóstico, para mandar a quem dá suporte. O arquivo não
  // leva dado de cliente, senha nem chave. A geração roda em segundo plano; a tela pergunta de tempos em tempos.
  import { onDestroy } from 'svelte';
  import { chamar, executar, noDesktop, tratarErro } from '$lib/api';
  import { dataHora, inteiro } from '$lib/formato';
  import type { SituacaoRelatorio } from '$lib/tipos';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import { corDoEstado, filtrarSecoes, nomeDoEstado, pastaDoArquivo, type AbaRelatorio } from '../relatorio';

  let s = $state<SituacaoRelatorio | null>(null);
  let aoVivo = $state(false);
  let cnpj = $state('');
  let aba = $state<string>('problemas');
  let busca = $state('');
  let timer: ReturnType<typeof setTimeout> | undefined;

  /** Lê a situação; enquanto gera, pergunta de novo em 2 segundos. */
  async function carregar() {
    clearTimeout(timer);
    try {
      s = await chamar('sistema_relatorio', {});
      if (s.tarefa.ativo) timer = setTimeout(carregar, 2000);
    } catch (e) {
      tratarErro(e);
    }
  }
  $effect(() => {
    carregar();
  });
  onDestroy(() => clearTimeout(timer));

  async function gerar() {
    const r = await executar('sistema_relatorio_gerar', { ao_vivo: aoVivo, cnpj: aoVivo && cnpj.trim() ? cnpj.trim() : null });
    if (r) {
      s = r;
      timer = setTimeout(carregar, 1000);
    }
  }

  const rel = $derived(s?.relatorio ?? null);
  const gerando = $derived(!!s?.tarefa.ativo);
  const secoes = $derived(rel ? filtrarSecoes(rel.secoes, aba as AbaRelatorio, busca) : []);
  const totalItens = $derived(rel ? rel.secoes.reduce((a, x) => a + x.itens.length, 0) : 0);
  const abas = $derived([
    { id: 'problemas', rotulo: 'Falhas e atenções', contagem: rel ? rel.falhas + rel.atencoes : 0 },
    { id: 'falhas', rotulo: 'Só falhas', contagem: rel?.falhas ?? 0 },
    { id: 'tudo', rotulo: 'Tudo', contagem: totalItens },
  ]);
</script>

<MoldeLista titulo="Relatório de funcionamento" semFicha
  explicacao="O que funciona e o que não funciona no Eng CRM deste computador: o programa, as bases, os cruzamentos entre elas, o uso das fontes nos Raio-X e, se você marcar, cada fonte da internet testada agora. O arquivo não leva dado de cliente, senha nem chave."
  bind:busca dicaBusca="Buscar no relatório (fonte, base, erro)" {abas} bind:aba>
  {#snippet numeros()}
    <div class="flex flex-wrap items-end gap-4" data-opcoes-relatorio>
      <label class="flex items-center gap-2 t-texto">
        <input type="checkbox" bind:checked={aoVivo} data-ao-vivo disabled={gerando} />
        Testar as fontes na internet agora (leva alguns minutos)
      </label>
      {#if aoVivo}
        <label class="t-legenda">
          <span class="rotulo">CNPJ da empresa de teste (vazio = CEMIG)</span>
          <input class="input w-56" bind:value={cnpj} placeholder="00.000.000/0000-00" data-cnpj-teste disabled={gerando} />
        </label>
      {/if}
      {#if rel}
        <div class="t-legenda"><div class="text-texto-3">Falhas</div><div class="t-cartao text-perigo" data-falhas>{inteiro(rel.falhas)}</div></div>
        <div class="t-legenda"><div class="text-texto-3">Atenções</div><div class="t-cartao text-alerta" data-atencoes>{inteiro(rel.atencoes)}</div></div>
        <div class="t-legenda"><div class="text-texto-3">Gerado em</div><div class="t-texto">{dataHora(rel.gerado_em)}{rel.ao_vivo ? ' · com teste ao vivo' : ''}</div></div>
      {/if}
    </div>
    {#if gerando && s}
      <p class="mt-2 t-legenda text-texto-2" data-gerando>Gerando: {s.tarefa.etapa || s.tarefa.titulo}…</p>
    {:else if s?.tarefa.erro}
      <p class="mt-2 t-legenda text-perigo">A última geração falhou: {s.tarefa.erro}</p>
    {/if}
    {#if rel?.arquivo}
      <p class="mt-2 flex flex-wrap items-center gap-2 t-legenda text-texto-2" data-arquivo-relatorio>
        <span>Arquivo para mandar: <span class="font-mono">{rel.arquivo}</span></span>
        {#if noDesktop}
          <button class="btn btn-sm" onclick={() => executar('sistema_abrir_pasta', { caminho: pastaDoArquivo(rel.arquivo ?? '') })}>Abrir a pasta</button>
        {/if}
      </p>
    {/if}
  {/snippet}
  {#snippet acao()}
    <button class="btn btn-primario" disabled={gerando} onclick={gerar} data-gerar-relatorio>{gerando ? 'Gerando…' : 'Gerar relatório'}</button>
  {/snippet}
  {#snippet resumo()}{rel ? `${inteiro(secoes.reduce((a, x) => a + x.itens.length, 0))} item(ns)` : ''}{/snippet}
  {#if !s}
    <Carregando />
  {:else if !rel}
    <Vazio titulo="Nenhum relatório gerado ainda" texto={'Clique em "Gerar relatório". Para testar a internet, marque a opção do teste ao vivo.'} />
  {:else if !secoes.length}
    <Vazio titulo={aba === 'tudo' ? 'Nada com essa busca' : 'Nenhum problema nesta aba'} texto="Troque a aba ou a busca para ver os outros itens." />
  {:else}
    <div class="space-y-4" data-secoes-relatorio>
      {#each secoes as sc (sc.titulo)}
        <section class="card" data-secao={sc.titulo}>
          <div class="card-titulo">{sc.titulo}</div>
          <p class="px-4 pt-2 t-legenda text-texto-3">{sc.explicacao}</p>
          <ul class="divide-y divide-borda">
            {#each sc.itens as i, k (k)}
              <li class="flex items-start gap-3 px-4 py-2 t-texto" data-item-relatorio={i.estado}>
                <span class="mt-1.5 h-2 w-2 shrink-0 rounded-full {corDoEstado(i.estado)}" title={nomeDoEstado(i.estado)}></span>
                <span class="w-72 shrink-0 font-medium">{i.nome}</span>
                <span class="min-w-0 flex-1">
                  <span>{i.valor}</span>
                  {#if i.detalhe}<span class="block t-legenda text-texto-2">{i.detalhe}</span>{/if}
                </span>
              </li>
            {/each}
          </ul>
        </section>
      {/each}
    </div>
  {/if}
</MoldeLista>
