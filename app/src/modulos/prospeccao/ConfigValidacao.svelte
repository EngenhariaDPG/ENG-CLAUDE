<script lang="ts">
  import { onMount } from 'svelte';
  import { abrirLink, chamar, executar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { ConfigValidacao, LugarMaps, Preferencias, StatusValidacao, ValidacaoPublica } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  let cfg = $state<ValidacaoPublica | null>(null);
  let st = $state<StatusValidacao | null>(null);
  let testando = $state(false);
  let resultadoTeste = $state<LugarMaps[] | null>(null);

  async function carregar() {
    try {
      cfg = (await chamar('sistema_preferencias')).validacao;
      st = await chamar('validacao_status').catch(() => null);
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  function numeros(c: ValidacaoPublica): ConfigValidacao {
    return { ...c, maps_limite_mes: Number(c.maps_limite_mes), limite_compartilhado: Number(c.limite_compartilhado) };
  }
  async function salvar() {
    if (!cfg) return;
    const r = await executar('sistema_preferencias_salvar', { validacao: numeros(cfg) }, 'Validação salva');
    if (r) {
      cfg = r.validacao;
      st = await chamar('validacao_status').catch(() => null);
    }
  }
  async function removerChave() {
    if (!cfg) return;
    const r = await executar('sistema_preferencias_salvar', { validacao: { ...numeros(cfg), maps_chave: '-' } }, 'Chave do Google removida');
    if (r) cfg = r.validacao;
  }
  // F24-R01: a chave do Portal da Transparência (os contratos federais no Raio-X)
  let testandoPortal = $state(false);
  async function testarPortal() {
    if (!cfg) return;
    testandoPortal = true;
    try {
      toast.ok(await chamar('validacao_testar_transparencia', { chave: cfg.transparencia_chave || null }));
    } catch (e) {
      tratarErro(e);
    } finally {
      testandoPortal = false;
    }
  }
  async function removerPortal() {
    if (!cfg) return;
    const r = await executar('sistema_preferencias_salvar', { validacao: { ...numeros(cfg), transparencia_chave: '-' } }, 'Chave do Portal removida');
    if (r) cfg = r.validacao;
  }
  async function testar() {
    if (!cfg) return;
    testando = true;
    resultadoTeste = null;
    try {
      const r = await chamar('validacao_testar_maps', { chave: cfg.maps_chave || null });
      resultadoTeste = r.resultados;
      toast.ok(r.resultados.length ? 'A chave funciona' : 'A chave funciona (a busca de teste não achou nada)');
    } catch (e) {
      tratarErro(e);
    } finally {
      testando = false;
    }
  }
</script>

<section class="card mb-4" id="validacao">
  <div class="card-titulo">Validação dos contatos <span class="font-normal text-texto-3">o telefone e o e-mail da Receita ainda são da empresa?</span></div>
  {#if !cfg}
    <Carregando />
  {:else}
    <form class="space-y-4 p-4" onsubmit={(e) => { e.preventDefault(); salvar(); }}>
      <p class="t-legenda text-texto-2">
        Depois da pesquisa, o Eng confere cada contato da Receita com o site da empresa e outros sites achados na busca. Sites de consulta de CNPJ não contam, porque só copiam a Receita.
        Também procura o mesmo telefone ou e-mail em outras empresas da base (sinal de contador) e testa se o domínio do e-mail recebe e-mail.
        Com uma chave do Google, confere também no <b>Google Maps</b>.
      </p>
      <div class="grade-form">
        <Campo rotulo="Chave da API do Google (opcional)" dica={cfg.chave_final ? `Salva (${cfg.chave_final}); em branco mantém a atual` : 'Sem chave, valida sem o Maps'}>
          <input class="input font-mono" type="password" bind:value={cfg.maps_chave} placeholder={cfg.chave_final ? '••••••••••••' : 'AIza…'} autocomplete="off" />
        </Campo>
        <Campo rotulo="Consultas ao Maps por mês" dica="O Google dá 1.000 grátis por mês nesta faixa; acima disso cobra (cerca de US$ 35 por mil)">
          <input class="input w-28" type="number" min="0" bind:value={cfg.maps_limite_mes} />
        </Campo>
        <div class="space-y-1.5 self-end pb-1 t-texto">
          <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.maps_automatico} /> Consultar o Maps sozinho para os leads que passam da nota mínima</label>
          <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.verificar_email_dominio} /> Conferir se o domínio do e-mail recebe e-mail</label>
        </div>
        <Campo rotulo="Provável contador a partir de" dica="Mesmo telefone/e-mail em quantas outras empresas da base">
          <div class="flex items-center gap-2 t-texto"><input class="input w-20" type="number" min="2" max="100" bind:value={cfg.limite_compartilhado} /> empresas</div>
        </Campo>
      </div>
      <!-- F24-R01: o Portal da Transparência (contratos federais no Raio-X), chave gratuita por e-mail -->
      <div class="rounded-[2px] border border-borda p-3" data-config-transparencia>
        <Campo rotulo="Chave do Portal da Transparência (opcional)" dica={cfg.tem_transparencia ? 'Salva; em branco mantém a atual' : 'Sem chave, o Raio-X pula os contratos federais do Portal'}>
          <div class="flex flex-wrap items-center gap-2">
            <input class="input max-w-md font-mono" type="password" bind:value={cfg.transparencia_chave} placeholder={cfg.tem_transparencia ? '••••••••••••' : 'cole a chave que chegou por e-mail'} autocomplete="off" data-chave-transparencia />
            <button type="button" class="btn btn-sm" disabled={testandoPortal || (!cfg.transparencia_chave && !cfg.tem_transparencia)} onclick={testarPortal}>{testandoPortal ? 'Testando…' : 'Testar'}</button>
            {#if cfg.tem_transparencia}<button type="button" class="btn btn-sm btn-fantasma" onclick={removerPortal}>Remover</button>{/if}
          </div>
        </Campo>
        <p class="mt-1 t-legenda text-texto-3">A chave é gratuita: cadastre o e-mail em
          <button type="button" class="link" onclick={() => abrirLink('https://portaldatransparencia.gov.br/api-de-dados/cadastrar-email')}>portaldatransparencia.gov.br/api-de-dados</button>
          e cole aqui a chave que chega. O Raio-X mostra os contratos federais da empresa.</p>
      </div>
      {#if st}
        <p class="t-legenda text-texto-3">{st.maps_configurado ? `Google Maps: ${st.maps_uso_mes} de ${st.maps_limite_mes} consultas usadas neste mês.` : 'Google Maps desligado (sem chave).'}</p>
      {/if}
      <details class="t-legenda text-texto-2">
        <summary class="cursor-pointer text-acento">Como conseguir a chave do Google</summary>
        <ol class="mt-1 list-decimal space-y-0.5 pl-5">
          <li>Entre no <button type="button" class="link" onclick={() => abrirLink('https://console.cloud.google.com/')}>Google Cloud Console</button> com a conta do escritório e crie um projeto (ex.: “Eng”).</li>
          <li>Ative o faturamento do projeto (o Google exige cartão, mas a cota grátis do mês cobre o limite acima).</li>
          <li>Em “APIs e serviços → Biblioteca”, ative a <b>Places API (New)</b>.</li>
          <li>Em “Credenciais”, crie uma <b>chave de API</b> e restrinja-a à Places API (New).</li>
          <li>Cole aqui, clique em <b>Testar a chave</b> e salve. A chave fica só neste computador.</li>
        </ol>
        <p class="mt-1">Por exigência do Google, os dados do Maps (telefone, endereço) são apagados do Eng depois de 30 dias; fica só a referência do lugar.</p>
      </details>
      {#if resultadoTeste}
        <ul class="rounded-[2px] bg-superficie-2 px-3 py-2 t-legenda">
          {#each resultadoTeste as r, i (i)}<li><b>{r.nome}</b> — {r.endereco}{r.telefone ? ` · ${r.telefone}` : ''}</li>{:else}<li>Nenhum lugar encontrado para o nome do escritório.</li>{/each}
        </ul>
      {/if}
      <div class="flex justify-end gap-2">
        {#if cfg.chave_final}<button type="button" class="btn btn-fantasma" onclick={removerChave}>Remover chave</button>{/if}
        <button type="button" class="btn" disabled={testando || (!cfg.maps_chave && !cfg.chave_final)} onclick={testar}>{testando ? 'Testando…' : 'Testar a chave'}</button>
        <button class="btn btn-primario">Salvar</button>
      </div>
    </form>
  {/if}
</section>
