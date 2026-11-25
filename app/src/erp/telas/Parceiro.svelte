<script lang="ts">
  // A ficha do cliente (ou fornecedor). Desde a 1.5 (F3-R04, docs/acabamento/fase-3.md) ela abre no
  // Resumo, não no formulário: o cabeçalho com o nome, o CNPJ, a cidade, o telefone (com o link de
  // WhatsApp) e o e-mail; três números clicáveis; as abas Resumo, Projetos, Orçamentos e contratos, OS,
  // Documentos, Contatos e Dados (o formulário de antes, em `cliente/DadosCliente.svelte`). O cadastro
  // novo (`id` vazio) abre direto no formulário, com o aviso de repetido (F3-R05).
  import { criar } from '../criar.svelte';
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { Parceiro, ResumoContrato, ResumoDocumento, ResumoEquipamento, ResumoOrcamento, ResumoOs, ResumoProjeto } from '../gerado/api';
  import EquipamentosDoCliente from './cliente/EquipamentosDoCliente.svelte';
  import { chamarCru } from '$lib/canal';
  import { mascaraCnpj, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import Kpi from '$lib/ui/Kpi.svelte';
  import CabecalhoFicha from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import DocumentosDe from '../ui/DocumentosDe.svelte';
  import Historico from '../ui/Historico.svelte';
  import ProjetosDoCliente from '../ui/ProjetosDoCliente.svelte';
  import DadosCliente from './cliente/DadosCliente.svelte';
  import ListasDoCliente from './cliente/ListasDoCliente.svelte';
  import { caminhoDoCliente, linkWhatsapp } from '../ficha';

  let { id }: { id?: number } = $props();

  let p = $state<Parceiro | null>(null);
  let projetos = $state<ResumoProjeto[]>([]);
  let orcamentos = $state<ResumoOrcamento[]>([]);
  let contratos = $state<ResumoContrato[]>([]);
  let ordens = $state<ResumoOs[]>([]);
  let documentos = $state<ResumoDocumento[]>([]);
  // fase 8 (F8-R01): os equipamentos da locadora
  let equipamentos = $state<ResumoEquipamento[]>([]);
  /** O vencido a receber do cliente no Financeiro (null: complemento desligado). */
  let vencido = $state<string | null>(null);
  let aba = $state('resumo');
  let versao = $state(0);
  let confirmarArquivo = $state(false);

  /** Carrega a ficha e o que é do cliente (as listas do ERP filtradas pelo id dele). */
  async function carregar() {
    if (!id) return;
    try {
      const c = id;
      const [pp, pr, orc, ct, os, docs, eqs] = await Promise.all([
        chamar('parceiro_ver', { id: c }),
        chamar('projeto_listar', { parceiro_id: c }),
        chamar('orcamento_listar', {}),
        chamar('contrato_listar', {}),
        chamar('os_listar', {}),
        chamar('documento_listar', { parceiro_id: c }),
        chamar('equipamento_listar', { parceiro_id: c }),
      ]);
      [p, projetos, documentos, equipamentos] = [pp, pr, docs, eqs];
      orcamentos = orc.filter((o) => o.parceiro_id === c);
      contratos = ct.filter((o) => o.parceiro_id === c);
      ordens = os.filter((o) => o.parceiro_id === c);
      vencido = await vencidoNoFinanceiro(pp);
    } catch (e) {
      tratarErro(e);
    }
  }

  /** Com o Financeiro ligado, o vencido do cliente vem da cobrança (pelo CNPJ/CPF). */
  async function vencidoNoFinanceiro(c: Parceiro): Promise<string | null> {
    try {
      if (!(await chamar('complemento_status')).ligado) return null;
      const devedores = await chamarCru<{ documento: string | null; total: string }[]>('fin_cobranca', {});
      return devedores.find((x) => x.documento && x.documento === c.dados.documento)?.total ?? '0';
    } catch {
      return null;
    }
  }
  onMount(carregar);

  // 1.6 (F5-R07): com o Eng CRM ligado, o menu "…" leva à ficha do mesmo cliente lá
  let comCrm = $state(false);
  onMount(() => {
    chamar('integracao_ver').then((t) => (comCrm = t.conexao.ligada), () => {});
  });
  const abrirNoCrm = () => p && executar('integracao_abrir_no_crm', { parceiro_id: p.id }, 'Abrindo o Eng CRM');

  const abertos = $derived(projetos.filter((x) => ['planejado', 'em_andamento', 'pausado'].includes(x.status)));
  const docsAtencao = $derived(documentos.filter((d) => d.situacao === 'vencendo' || d.situacao === 'vencido'));
  const ativos = $derived(contratos.filter((c) => c.status === 'ativo'));
  /** O que pede ação neste cliente: documentos, orçamentos sem resposta vencidos e OS atrasadas. */
  const pendencias = $derived([
    ...docsAtencao.map((d) => ({ t: `${d.situacao === 'vencido' ? 'Venceu' : 'Vence'}: ${d.dados.titulo}`, h: `#/documentos/${d.id}`, a: 'Abrir' })),
    ...orcamentos.filter((o) => o.status === 'enviado' && o.vencido).map((o) => ({ t: `Orçamento sem resposta: ${o.codigo}`, h: `#/orcamentos/${o.id}`, a: 'Abrir' })),
    ...ordens.filter((o) => o.atrasada).map((o) => ({ t: `OS atrasada: ${o.codigo} · ${o.titulo}`, h: `#/os/${o.id}`, a: 'Abrir' })),
  ]);
  const abas = $derived([
    { id: 'resumo', rotulo: 'Resumo' },
    { id: 'projetos', rotulo: 'Projetos', contagem: projetos.length },
    { id: 'vender', rotulo: 'Orçamentos e contratos', contagem: orcamentos.length + contratos.length },
    { id: 'os', rotulo: 'OS', contagem: ordens.length },
    { id: 'documentos', rotulo: 'Documentos', contagem: documentos.length },
    // fase 8: só aparece no cliente que tem equipamentos (a locadora)
    ...(equipamentos.length ? [{ id: 'equipamentos', rotulo: 'Equipamentos', contagem: equipamentos.length }] : []),
    { id: 'contatos', rotulo: 'Contatos', contagem: p?.dados.contatos.length ?? 0 },
    { id: 'dados', rotulo: 'Dados' },
  ]);
  const nome = $derived(p ? (p.dados.nome_fantasia ?? p.dados.nome) : '');

  async function arquivar() {
    if (!p) return;
    const r = await executar('parceiro_arquivar', { id: p.id, arquivar: !p.arquivado_em }, p.arquivado_em ? 'Cadastro reativado' : 'Cadastro arquivado');
    if (r) [p, versao] = [r, versao + 1];
  }
</script>

<div class="w-full px-6 py-5">
  {#if !id}
    <CabecalhoFicha caminho={[{ rotulo: 'Clientes', href: '#/clientes' }, { rotulo: 'Novo' }]} titulo="Novo cliente ou fornecedor" />
    <DadosCliente />
  {:else if !p}
    <Carregando />
  {:else}
    {@const zap = linkWhatsapp(p.dados.telefone)}
    <CabecalhoFicha caminho={caminhoDoCliente(nome)} titulo={nome}
      situacao={p.arquivado_em ? { texto: 'arquivado', tom: 'cinza' } : { texto: [p.dados.cliente && 'cliente', p.dados.fornecedor && 'fornecedor'].filter(Boolean).join(' e '), tom: 'azul' }}
      principal={{ rotulo: 'Novo projeto', acao: () => criar('projeto', { cliente: p!.id }), desligada: !!p.arquivado_em }}
      acoes={[
        ...(comCrm ? [{ rotulo: 'Abrir no Eng CRM', acao: abrirNoCrm }] : []),
        { rotulo: p.arquivado_em ? 'Reativar o cadastro' : 'Arquivar o cadastro', perigo: !p.arquivado_em, acao: () => (p?.arquivado_em ? arquivar() : (confirmarArquivo = true)) },
      ]}>
      {#snippet detalhe()}
        {#if p?.dados.documento}<span class="font-mono">{p.dados.tipo_pessoa === 'pj' ? mascaraCnpj(p.dados.documento) : p.dados.documento}</span>{/if}
        {#if p?.dados.cidade}<span>{p.dados.cidade}{p.dados.uf ? `/${p.dados.uf}` : ''}</span>{/if}
        {#if p?.dados.telefone}<span>{p.dados.telefone}{#if zap} · <a class="link" href={zap} target="_blank" rel="noreferrer">WhatsApp</a>{/if}</span>{/if}
        {#if p?.dados.email}<a class="link" href={`mailto:${p.dados.email}`}>{p.dados.email}</a>{/if}
      {/snippet}
      {#snippet botoes()}<button class="btn" onclick={() => p && criar('orcamento', { cliente: p.id })}>Novo orçamento</button>{/snippet}
    </CabecalhoFicha>

    <div class="mb-4 grid gap-3 sm:grid-cols-3" data-numeros>
      <Kpi rotulo="Projetos abertos" valor={String(abertos.length)} detalhe={`${projetos.length} no total`} onclick={() => (aba = 'projetos')} />
      {#if vencido !== null}
        <Kpi rotulo="Vencido a receber" valor={moeda(vencido)} tom={Number(vencido) > 0 ? 'alerta' : 'normal'} detalhe="no Financeiro" onclick={() => ir('/financeiro')} />
      {:else}
        <Kpi rotulo="Contratos ativos" valor={String(ativos.length)} detalhe={`${orcamentos.length} orçamento(s)`} onclick={() => (aba = 'vender')} />
      {/if}
      <Kpi rotulo="Documentos que vencem" valor={String(docsAtencao.length)} tom={docsAtencao.length ? 'alerta' : 'normal'} detalhe={`${documentos.length} documento(s)`} onclick={() => (aba = 'documentos')} />
    </div>

    <Abas {abas} bind:atual={aba} />
    <div class="mt-4">
      {#if aba === 'resumo'}
        <div class="grid gap-4 lg:grid-cols-[1fr_320px]">
          <div class="space-y-4">
            <ProjetosDoCliente cliente={p.id} />
            <ListasDoCliente {orcamentos} {contratos} ordens={[]} so="abertos" />
          </div>
          <div class="space-y-4">
            <section class="card">
              <div class="card-titulo">Precisa de você <span class="font-normal text-texto-3">{pendencias.length}</span></div>
              {#each pendencias as x (x.h)}
                <a class="flex items-center gap-2 px-4 py-2 t-texto hover:bg-superficie-2" href={x.h}><span class="min-w-0 flex-1 truncate">{x.t}</span><span class="text-acento">{x.a}</span></a>
              {:else}
                <p class="px-4 py-3 t-legenda text-texto-3">Nada pendente com este cliente.</p>
              {/each}
            </section>
            <Historico entidade="parceiro" id={p.id} {versao} />
          </div>
        </div>
      {:else if aba === 'projetos'}
        <ProjetosDoCliente cliente={p.id} />
      {:else if aba === 'vender'}
        <ListasDoCliente {orcamentos} {contratos} ordens={[]} />
      {:else if aba === 'os'}
        <ListasDoCliente orcamentos={[]} contratos={[]} {ordens} />
      {:else if aba === 'equipamentos'}
        <EquipamentosDoCliente cliente={p.id} lista={equipamentos} />
      {:else if aba === 'documentos'}
        <DocumentosDe alvo="parceiro" id={p.id} nome={p.dados.nome} />
      {:else if aba === 'contatos'}
        <section class="card">
          <div class="card-titulo">Contatos <button class="btn btn-sm ml-auto font-normal" onclick={() => (aba = 'dados')}>Editar</button></div>
          {#each p.dados.contatos as c (c.id)}
            {@const z = linkWhatsapp(c.telefone)}
            <div class="flex flex-wrap items-center gap-x-3 px-4 py-2 t-texto">
              <span class="font-medium">{c.nome}</span>{#if c.principal}<span class="t-legenda text-texto-3">principal</span>{/if}
              {#if c.cargo}<span class="text-texto-2">{c.cargo}</span>{/if}
              {#if c.telefone}<span>{c.telefone}{#if z} · <a class="link" href={z} target="_blank" rel="noreferrer">WhatsApp</a>{/if}</span>{/if}
              {#if c.email}<a class="link" href={`mailto:${c.email}`}>{c.email}</a>{/if}
            </div>
          {:else}
            <p class="px-4 py-3 t-legenda text-texto-3">Nenhum contato. Quem recebe as propostas e acompanha as visitas?</p>
          {/each}
        </section>
      {:else}
        <DadosCliente {id} inicial={p} onsalvo={(n) => { p = n; versao += 1; }} />
      {/if}
    </div>
  {/if}
</div>


<Confirmar bind:aberto={confirmarArquivo} titulo="Arquivar o cadastro?" texto="Ele sai das listas, mas nada é apagado: dá para ver em “Ver arquivados” e reativar quando quiser." rotulo="Arquivar" onconfirmar={arquivar} />
