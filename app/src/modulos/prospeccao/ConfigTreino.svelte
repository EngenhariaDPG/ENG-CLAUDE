<script lang="ts">
  // Treino da IA de vendas (ADR 0038): o manual de vendas que a IA segue ao escrever (editável; o
  // padrão vem com o Eng) e o que ela aprendeu com as suas correções (ver e esquecer).
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { data } from '$lib/formato';
  import type { Correcao, ManualVendas } from '$lib/tipos';
  import Carregando from '$lib/ui/Carregando.svelte';

  const CANAIS: Record<string, string> = { whatsapp: 'WhatsApp', email: 'E-mail', ligacao: 'Ligação', visita: 'Visita' };
  let manual = $state<ManualVendas | null>(null);
  let texto = $state('');
  let correcoes = $state<Correcao[] | null>(null);
  let editando = $state(false);
  let salvando = $state(false);

  async function carregar() {
    try {
      [manual, correcoes] = await Promise.all([chamar('manual_vendas_ver', {}), chamar('correcao_listar', {})]);
      texto = manual?.texto ?? '';
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  async function salvar(padrao = false) {
    salvando = true;
    const r = await executar('manual_vendas_salvar', { texto: padrao ? null : texto }, padrao ? 'Manual de volta ao padrão' : 'Manual de vendas salvo');
    if (r) {
      manual = r;
      texto = r.texto;
      editando = false;
    }
    salvando = false;
  }
  async function esquecer(c: Correcao) {
    if (await executar('correcao_esquecer', { id: c.id }, 'A IA esqueceu essa correção')) correcoes = (correcoes ?? []).filter((x) => x.id !== c.id);
  }
</script>

<section class="card" id="treino">
  <div class="card-titulo"><span>Treino da IA de vendas</span></div>
  <div class="space-y-4 p-4 text-[13px]">
    {#if !manual || !correcoes}
      <Carregando />
    {:else}
      <div>
        <div class="mb-1 flex items-center gap-2">
          <span class="font-medium">Manual de vendas</span>
          <span class="text-[12px] text-texto-3">{manual.padrao ? 'o padrão do Eng' : 'editado por você'}</span>
          {#if !editando}
            <button class="btn btn-sm ml-auto" onclick={() => (editando = true)}>Editar</button>
          {/if}
        </div>
        <p class="mb-2 text-[12px] text-texto-3">
          A IA segue este manual ao escrever as mensagens das campanhas: dor → ganho, gatilhos usados com honestidade (prova social, autoridade, urgência e escassez só quando reais), estrutura por canal, SPIN e objeções (na ligação e na visita) e o que nunca fazer.
          Seções começam com "## ". Escreva do jeito que você vende.
        </p>
        {#if editando}
          <textarea class="input font-mono text-[12px]" rows="18" bind:value={texto}></textarea>
          <div class="mt-2 flex gap-2">
            <button class="btn btn-sm btn-fantasma" disabled={salvando} onclick={() => salvar(true)}>Voltar ao padrão</button>
            <span class="ml-auto flex gap-2">
              <button class="btn btn-sm" onclick={() => { editando = false; texto = manual?.texto ?? ''; }}>Cancelar</button>
              <button class="btn btn-sm btn-primario" disabled={salvando} onclick={() => salvar()}>Salvar</button>
            </span>
          </div>
        {:else}
          <details class="rounded-[2px] border border-borda px-3 py-2">
            <summary class="cursor-pointer text-[12px] text-texto-2">Ler o manual</summary>
            <pre class="mt-2 font-sans text-[12px] whitespace-pre-wrap text-texto-2">{manual.texto}</pre>
          </details>
        {/if}
      </div>

      <div>
        <div class="mb-1 flex items-center gap-2">
          <span class="font-medium">O que a IA aprendeu com as suas correções</span>
          <span class="text-[12px] text-texto-3">{correcoes.length} correção(ões)</span>
        </div>
        <p class="mb-2 text-[12px] text-texto-3">
          Quando você corrige uma mensagem que a IA escreveu (na tela do lead), o Eng guarda o antes e o depois. As 3 correções mais recentes do mesmo canal (as da mesma campanha primeiro) vão de exemplo nas mensagens novas. "Esquecer" tira a correção dos exemplos.
        </p>
        {#if !correcoes.length}
          <p class="text-[12px] text-texto-3">Nenhuma correção ainda. Corrija uma mensagem da IA na tela do lead e ela aparece aqui.</p>
        {:else}
          <div class="flex flex-col gap-2">
            {#each correcoes as c (c.id)}
              <div class="rounded-[2px] border border-borda">
                <div class="flex items-center gap-2 border-b border-borda px-3 py-1.5 text-[12px] text-texto-3">
                  <span class="font-medium text-texto-2">{CANAIS[c.canal] ?? c.canal}</span>
                  {#if c.campanha_nome}<span>· {c.campanha_nome}</span>{/if}
                  <span>· {data(c.atualizado_em)}</span>
                  {#if c.lead_id}<a class="link" href={`#/leads/${c.lead_id}`}>ver lead</a>{/if}
                  <button class="btn btn-fantasma btn-sm ml-auto text-perigo" onclick={() => esquecer(c)}>Esquecer</button>
                </div>
                <div class="grid gap-0 md:grid-cols-2">
                  <div class="border-borda px-3 py-2 md:border-r">
                    <div class="rotulo">A IA escreveu</div>
                    {#if c.assunto_antes}<div class="text-[12px] font-medium">{c.assunto_antes}</div>{/if}
                    <p class="text-[12px] whitespace-pre-wrap text-texto-3 line-through decoration-texto-3/40">{c.antes}</p>
                  </div>
                  <div class="px-3 py-2">
                    <div class="rotulo">Você corrigiu para</div>
                    {#if c.assunto_depois}<div class="text-[12px] font-medium">{c.assunto_depois}</div>{/if}
                    <p class="text-[12px] whitespace-pre-wrap">{c.depois}</p>
                  </div>
                </div>
              </div>
            {/each}
          </div>
        {/if}
      </div>
    {/if}
  </div>
</section>
