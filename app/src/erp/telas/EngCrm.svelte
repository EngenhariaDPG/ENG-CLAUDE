<script lang="ts">
  // O Eng CRM (o antigo Eng Comercial) conversando com o ERP (0.7, ADR 0043). Em cima, a conexão: o
  // endereço e a chave que a tela de integração do Eng CRM mostra, ligar e a última conversa. No meio,
  // a caixa de entrada: a venda fechada vira contrato (rascunho) ou OS; o "Orçar no ERP" vira
  // orçamento (rascunho); a perda é só para saber. Embaixo, os avisos que o ERP mandou de volta
  // (proposta, contrato, OS, fatura). Nada vira contrato ativo sozinho: quem decide é o engenheiro.
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { Entrada, ResumoLegado, TelaIntegracao } from '../gerado/api';
  import { dataHora, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  let t = $state<TelaIntegracao | null>(null);
  let endereco = $state('http://127.0.0.1:8794');
  let chave = $state('');
  let ocupado = $state(false);
  let legado = $state<ResumoLegado | null>(null);

  async function carregar() {
    try {
      t = await chamar('integracao_ver');
      endereco = t.conexao.endereco;
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  async function salvar(ligada: boolean) {
    ocupado = true;
    const r = await executar('integracao_salvar', { dados: { endereco, chave, ligada } }, ligada ? 'Ligado ao Eng CRM' : 'Integração desligada');
    ocupado = false;
    if (r) {
      t = r;
      chave = '';
      if (ligada) await conversar();
    }
  }
  /** Liga ao Eng CRM deste computador (o ERP lê o endereço e a chave da configuração dele). */
  async function ligarLocal() {
    ocupado = true;
    const r = await executar('integracao_ligar_local', {}, 'Ligado ao Eng CRM deste computador');
    ocupado = false;
    if (r) {
      t = r;
      await conversar();
    }
  }
  async function conversar() {
    ocupado = true;
    const c = await executar('crm_conversar', {});
    ocupado = false;
    // Um resumo do que a conversa fez; os erros por cliente ficam no "último erro" da conexão.
    if (c?.conversou) {
      const partes = [c.carga && `${c.carga} cadastro(s) trazidos`, c.lidos && `${c.lidos} aviso(s) lidos`, c.enviados && `${c.enviados} aviso(s) mandados`].filter(Boolean);
      toast.info(partes.length ? partes.join(', ') : 'Conversou: nada de novo');
    }
    await carregar();
  }
  async function importarGestao() {
    ocupado = true;
    legado = await executar('crm_importar_legado', {}, 'Eng Gestão importado');
    ocupado = false;
    await carregar();
  }
  /** Resolve o pedido e abre o que foi criado. */
  async function criar(e: Entrada, cmd: 'integracao_criar_contrato' | 'integracao_criar_os' | 'integracao_criar_orcamento', rota: string) {
    const id = await executar(cmd, { id: e.id }, 'Rascunho criado');
    if (id !== null) ir(`${rota}/${id}`);
  }
  async function descartar(e: Entrada) {
    const motivo = e.tipo === 'perda' ? '' : (prompt('Por que descartar?') ?? '');
    if (e.tipo !== 'perda' && !motivo.trim()) return;
    const r = await executar('integracao_descartar', { id: e.id, motivo }, e.tipo === 'perda' ? 'Ciente' : 'Descartado');
    if (r) t = r;
  }
  async function reenviar(id: string) {
    const r = await executar('integracao_reenviar', { id }, 'Volta para a fila');
    if (r) t = r;
  }
  const TIPO: Record<string, [string, 'verde' | 'azul' | 'cinza' | 'amarelo']> = {
    venda: ['Venda fechada', 'verde'],
    orcar: ['Orçar', 'azul'],
    perda: ['Perdida', 'cinza'],
  };
  const pendentes = $derived((t?.entradas ?? []).filter((e) => !e.resolvido_em));
  const resolvidos = $derived((t?.entradas ?? []).filter((e) => e.resolvido_em));
</script>

<div class="w-full space-y-4 px-6 py-5">
  <div class="flex items-center gap-2">
    <h1 class="text-lg font-semibold">Eng CRM</h1>
    {#if t?.conexao.ligada}<Badge texto="ligado" tom="verde" />{:else if t}<Badge texto="desligado" tom="cinza" />{/if}
    {#if t?.conexao.ligada}<button class="btn ml-auto" disabled={ocupado} onclick={conversar}>{ocupado ? 'Conversando…' : 'Conversar agora'}</button>{/if}
  </div>
  {#if !t}
    <Carregando />
  {:else}
    <!-- o Eng CRM deste computador: ligar sem copiar nada, ou dizer onde abrir a porta (0.8) -->
    {#if t.crm_local && !t.conexao.ligada}
      <section class="card flex flex-wrap items-center gap-3 border-acento/40 px-4 py-3 text-[13px]">
        {#if t.crm_local.porta_aberta}
          <span class="flex-1">Achei o <b>Eng CRM neste computador</b>, com a porta de integração aberta. Ligue e os clientes e os serviços dele vêm para cá.</span>
          <button class="btn btn-primario" disabled={ocupado} onclick={ligarLocal}>{ocupado ? 'Ligando…' : 'Ligar ao Eng CRM deste computador'}</button>
        {:else}
          <span class="flex-1">O <b>Eng CRM está neste computador</b>, mas a porta de integração está fechada. No Eng CRM: <b>Configurações → Integração com o Eng ERP → abrir a porta</b>. Depois o ERP liga sozinho em até um minuto (ou clique aqui).</span>
          <button class="btn" disabled={ocupado} onclick={ligarLocal}>Tentar de novo</button>
        {/if}
      </section>
    {/if}
    <section class="card">
      <div class="card-titulo">Conexão</div>
      <div class="grid gap-3 p-4 text-[13px] sm:grid-cols-[1fr_1fr_auto]">
        <label class="flex flex-col gap-1 text-[12px] text-texto-2">Endereço (o que a tela de integração do Eng CRM mostra)
          <input class="input" bind:value={endereco} placeholder="http://127.0.0.1:8794" /></label>
        <label class="flex flex-col gap-1 text-[12px] text-texto-2">Chave {t.tem_chave ? '(já gravada; preencha só para trocar)' : ''}
          <input class="input font-mono" type="password" bind:value={chave} autocomplete="off" /></label>
        <div class="flex items-end gap-2">
          {#if t.conexao.ligada}
            <button class="btn" disabled={ocupado} onclick={() => salvar(true)}>Gravar</button>
            <button class="btn btn-fantasma" disabled={ocupado} onclick={() => salvar(false)}>Desligar</button>
          {:else}
            <button class="btn btn-primario" disabled={ocupado} onclick={() => salvar(true)}>Ligar</button>
          {/if}
        </div>
        <p class="text-[12px] text-texto-3 sm:col-span-3">
          {#if t.conexao.ultima_conversa_em}Última conversa {dataHora(t.conexao.ultima_conversa_em)} com {t.conexao.escritorio || 'o Eng CRM'} (versão {t.conexao.versao_crm ?? '—'}).{:else}No Eng CRM: Configurações → Integração com o Eng ERP → abrir a porta; copie o endereço e a chave para cá.{/if}
          Com a integração ligada, o ERP conversa a cada minuto: traz clientes e serviços, recebe as vendas e os pedidos de orçamento e avisa o que acontece aqui.
        </p>
        {#if t.conexao.ultimo_erro}<p class="rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-[12px] text-alerta sm:col-span-3">{t.conexao.ultimo_erro}</p>{/if}
      </div>
    </section>

    <section class="card">
      <div class="card-titulo">Caixa de entrada {#if pendentes.length}<Badge texto={String(pendentes.length)} tom="amarelo" />{/if}</div>
      <table class="tabela">
        <thead><tr><th>Chegou</th><th></th><th>Cliente</th><th>O quê</th><th class="text-right">Valor</th><th></th></tr></thead>
        <tbody>
          {#each pendentes as e (e.id)}
            <tr>
              <td class="text-[12px] whitespace-nowrap">{dataHora(e.recebido_em)}</td>
              <td><Badge texto={TIPO[e.tipo]?.[0] ?? e.tipo} tom={TIPO[e.tipo]?.[1] ?? 'cinza'} /></td>
              <td>{e.cliente}</td>
              <td><div>{e.titulo}</div><div class="text-[11px] text-texto-3">{e.oportunidade_codigo}</div></td>
              <td class="num text-right">{e.valor ? moeda(e.valor) : '—'}</td>
              <td class="text-right whitespace-nowrap">
                {#if e.tipo === 'venda'}
                  <button class="btn btn-primario btn-sm" onclick={() => criar(e, 'integracao_criar_contrato', '/contratos')}>Abrir contrato</button>
                  <button class="btn btn-sm" onclick={() => criar(e, 'integracao_criar_os', '/os')}>Abrir OS</button>
                {:else if e.tipo === 'orcar'}
                  <button class="btn btn-primario btn-sm" onclick={() => criar(e, 'integracao_criar_orcamento', '/orcamentos')}>Fazer o orçamento</button>
                {/if}
                <button class="btn btn-fantasma btn-sm" onclick={() => descartar(e)}>{e.tipo === 'perda' ? 'Ciente' : 'Descartar'}</button>
              </td>
            </tr>
          {:else}
            <tr><td colspan="6" class="py-4 text-center text-[13px] text-texto-3">Nada esperando. As vendas fechadas e os pedidos "Orçar no ERP" do Eng CRM aparecem aqui.</td></tr>
          {/each}
        </tbody>
      </table>
      {#if resolvidos.length}
        <details class="px-4 py-2 text-[12px] text-texto-2"><summary class="cursor-pointer">Resolvidos ({resolvidos.length})</summary>
          <ul class="mt-1 space-y-0.5">{#each resolvidos as e (e.id)}<li>{dataHora(e.resolvido_em ?? '')} · {e.oportunidade_codigo} {e.titulo} → {e.resolucao_texto ?? e.resolucao}</li>{/each}</ul>
        </details>
      {/if}
    </section>

    <section class="card">
      <div class="card-titulo">Avisos mandados ao Eng CRM</div>
      <table class="tabela">
        <tbody>
          {#each t.saidas.slice(0, 30) as s (s.id)}
            <tr>
              <td class="text-[12px] whitespace-nowrap">{dataHora(s.criado_em)}</td>
              <td class="text-[12px]">{s.tipo} {s.referencia}</td>
              <td class="text-[12px]">{s.id.split('-').slice(-1)[0]}</td>
              <td class="text-[12px] {s.situacao === 'erro' ? 'text-perigo' : 'text-texto-3'}">{s.enviado_em ? `${s.situacao}${s.texto ? `: ${s.texto}` : ''}` : 'na fila'}</td>
              <td class="text-right">{#if s.situacao === 'erro'}<button class="btn btn-sm" onclick={() => reenviar(s.id)}>Mandar de novo</button>{/if}</td>
            </tr>
          {:else}
            <tr><td class="py-4 text-center text-[13px] text-texto-3">Nenhum aviso ainda. Proposta enviada, contrato ativo, OS concluída e fatura atrasada dos clientes do Eng CRM viram avisos.</td></tr>
          {/each}
        </tbody>
      </table>
    </section>

    {#if t.conexao.ligada}
      <section class="card px-4 py-3 text-[13px]">
        <div class="font-medium">Dados do antigo Eng Gestão</div>
        <p class="mt-1 text-[12px] text-texto-2">
          Os contratos ativos viram contratos em rascunho, continuando do mês que vem (confira e ative); as contas em aberto vão para o Financeiro.
          Importar de novo não repete nada.
          {#if t.conexao.legado_importado_em}<span>Importado em {dataHora(t.conexao.legado_importado_em)}.</span>{/if}
        </p>
        <button class="btn mt-2" disabled={ocupado} onclick={importarGestao}>Importar do Eng Gestão</button>
        {#if legado}
          <p class="mt-2 text-[12px]">{legado.contratos} contrato(s) e {legado.titulos} conta(s) importados; {legado.clientes} cliente(s) conferidos; {legado.repetidos} já importados antes.
            {#if legado.contratos_fora.length}Ficaram de fora: {legado.contratos_fora.join('; ')}.{/if}
            {#if legado.titulos_fora}{legado.titulos_fora} conta(s) paga(s), cancelada(s) ou sem o Financeiro instalado.{/if}</p>
        {/if}
      </section>
    {/if}
  {/if}
</div>
