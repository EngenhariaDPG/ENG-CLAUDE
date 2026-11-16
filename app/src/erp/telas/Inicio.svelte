<script lang="ts">
  // Início do Eng ERP: o painel dos contratos (ativos, a renovar, reajustes, parcelas a cobrar e as
  // dos próximos 30 dias), o das OS (hoje, atrasadas, concluídas a faturar), os primeiros passos
  // (empresa, custo da hora, catálogo, clientes, IA local, backup) e o que vem nas próximas versões.
  import PopupGestao from '../ui/PopupGestao.svelte';
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { Backups, CustoHora, Empresa, Painel, PainelDocumentos, PainelOs, PainelProjetos, ResumoParceiro, ResumoServico, StatusIa } from '../gerado/api';
  import Badge from '$lib/ui/Badge.svelte';
  import { deQuem, SITUACAO, tipoCurto } from './documentos/comum';
  import { data as dataBr, moeda } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Kpi from '$lib/ui/Kpi.svelte';
  import Icone from '../ui/Icone.svelte';

  let empresa = $state<Empresa | null>(null);
  let ia = $state<StatusIa | null>(null);
  let backups = $state<Backups | null>(null);
  let horas = $state<CustoHora[]>([]);
  let servicos = $state<ResumoServico[]>([]);
  let clientes = $state<ResumoParceiro[]>([]);
  let painel = $state<Painel | null>(null);
  let painelOs = $state<PainelOs | null>(null);
  /** Os documentos vencidos e os que vencem em 30 dias (1.1). */
  let docs = $state<PainelDocumentos | null>(null);
  /** Os projetos e as etapas atrasados ou terminando em 7 dias (1.2). */
  let projetos = $state<PainelProjetos | null>(null);
  /** O que o Eng CRM mandou e ainda espera alguém (null: integração desligada). */
  let doCrm = $state<number | null>(null);

  onMount(async () => {
    try {
      [empresa, backups, horas, servicos, clientes] = await Promise.all([
        chamar('empresa_ver'),
        chamar('backup_listar'),
        chamar('custo_hora_listar'),
        chamar('servico_listar'),
        chamar('parceiro_listar', { papel: 'cliente' }),
      ]);
      ia = await chamar('ia_status');
      [painel, painelOs, docs, projetos] = await Promise.all([chamar('contrato_painel'), chamar('os_painel'), chamar('documento_painel'), chamar('projeto_painel')]);
      const crm = await chamar('integracao_ver');
      doCrm = crm.conexao.ligada ? crm.pendentes : null;
    } catch (e) {
      tratarErro(e);
    }
  });

  const ultimoBackup = $derived(backups?.arquivos[0] ?? null);
  const passos = $derived([
    {
      feito: !!empresa?.razao_social,
      titulo: 'Dados da empresa',
      texto: empresa?.razao_social
        ? `${empresa.razao_social}${empresa.cnpj ? ' · CNPJ preenchido' : ''}`
        : 'Razão social, CNPJ, CREA e regime tributário: saem nos orçamentos e guiam os impostos.',
      link: '#/empresa',
      acao: empresa?.razao_social ? 'Revisar' : 'Preencher',
    },
    {
      feito: horas.length > 0,
      titulo: 'Custo da hora',
      texto: horas.length
        ? `${horas.find((h) => h.dados.padrao)?.dados.nome ?? horas[0].dados.nome}: ${moeda(horas.find((h) => h.dados.padrao)?.valor_hora ?? horas[0].valor_hora)} por hora`
        : 'Quanto o mês custa ÷ as horas que você vende: a base do custo de todo serviço.',
      link: '#/custo-hora',
      acao: horas.length ? 'Ver' : 'Calcular',
    },
    {
      feito: servicos.length > 0,
      titulo: 'Catálogo de serviços',
      texto: servicos.length
        ? `${servicos.length} ${servicos.length === 1 ? 'serviço' : 'serviços'} com checklist e custo`
        : 'Os serviços que você vende sempre. Há modelos prontos (PMOC, NR-13, linha de vida, rigging…).',
      link: '#/catalogo',
      acao: servicos.length ? 'Ver' : 'Montar',
    },
    {
      feito: clientes.length > 0,
      titulo: 'Clientes',
      texto: clientes.length
        ? `${clientes.length === 500 ? '500+' : clientes.length} ${clientes.length === 1 ? 'cliente' : 'clientes'}`
        : 'Com o CNPJ, o Eng ERP busca os dados na Receita.',
      link: '#/clientes',
      acao: clientes.length ? 'Ver' : 'Cadastrar',
    },
    {
      feito: !!ia?.instalacao.instalado,
      titulo: 'IA local (opcional)',
      texto: ia?.instalacao.instalado
        ? `${ia.instalacao.modelo?.nome ?? 'Instalada'}${ia.instalacao.modelo_de ? ` · arquivo do ${ia.instalacao.modelo_de}` : ''}`
        : ia?.de_outros.length
          ? 'O Eng CRM já baixou um modelo: dá para usar o mesmo, sem baixar de novo.'
          : 'Só sugere: tudo funciona à mão sem ela.',
      link: '#/config',
      acao: ia?.instalacao.instalado ? 'Ver' : 'Configurar',
    },
    {
      feito: !!ultimoBackup,
      titulo: 'Backup',
      texto: ultimoBackup
        ? `Último: ${dataBr(ultimoBackup.data ?? null) || ultimoBackup.nome}${backups?.automatico ? ' · automático uma vez por dia' : ''}`
        : 'O backup automático roda uma vez por dia com o programa aberto. Dá para fazer um agora.',
      link: '#/config',
      acao: 'Ver',
    },
  ]);

  /** O que vem depois (vazio: o quadro some). */
  const PROXIMAS: [string, string][] = [];
</script>

<!-- o Eng Gestão antigo: pergunta uma vez só, com a integração ligada e nada importado (1.0) -->
<PopupGestao />
<div class="w-full space-y-4 px-6 py-5">
  <div>
    <h1 class="text-lg font-semibold">Bem-vindo ao Eng ERP</h1>
    <p class="text-[13px] text-texto-2">Orçamentos, contratos, ordens de serviço e financeiro da sua empresa de engenharia. Comece pelos passos abaixo.</p>
  </div>

  {#if doCrm}
    <a class="card flex items-center gap-3 px-4 py-3 text-[13px] hover:bg-superficie-2" href="#/crm">
      <span class="font-semibold">{doCrm}</span>
      <span>{doCrm === 1 ? 'venda ou pedido de orçamento chegou' : 'vendas ou pedidos de orçamento chegaram'} do Eng CRM e espera{doCrm === 1 ? '' : 'm'} você.</span>
      <span class="ml-auto btn btn-sm">Ver</span>
    </a>
  {/if}
  {#if projetos && (projetos.atrasados.length || projetos.etapas.length)}
    <!-- projetos atrasados e as etapas atrasadas ou que terminam nesta semana (1.2) -->
    <section class="card">
      <div class="card-titulo">
        Projetos: {projetos.em_andamento} em andamento{projetos.atrasados.length ? ` · ${projetos.atrasados.length} atrasado(s)` : ''}
        <a class="btn btn-sm ml-auto" href="#/projetos">Ver todos</a>
      </div>
      <div class="divide-y divide-borda text-[13px]">
        {#each projetos.atrasados.slice(0, 4) as p (p.id)}
          <a class="flex items-center gap-3 px-4 py-2 hover:bg-superficie-2" href="#/projetos/{p.id}">
            <span class="font-mono text-[12px] text-texto-3">{p.codigo}</span>
            <span class="font-medium">{p.dados.titulo}</span>
            <span class="text-[12px] text-texto-3">{p.parceiro_nome}</span>
            <span class="ml-auto text-[12px] text-perigo">entrega {p.dados.entrega_prevista ? dataBr(p.dados.entrega_prevista) : ''}{p.fim ? ` · cronograma até ${dataBr(p.fim)}` : ''}</span>
          </a>
        {/each}
        {#each projetos.etapas.slice(0, 6) as e (`${e.projeto_id}-${e.etapa}-${e.fim}`)}
          <a class="flex items-center gap-3 px-4 py-2 hover:bg-superficie-2" href="#/projetos/{e.projeto_id}">
            <span class="font-mono text-[12px] text-texto-3">{e.codigo}</span>
            <span>{e.etapa}</span>
            <span class="text-[12px] text-texto-3">{e.cliente}{e.responsavel ? ` · ${e.responsavel}` : ''}</span>
            <span class="ml-auto text-[12px] {e.atrasada ? 'text-perigo' : 'text-texto-2'}">{e.atrasada ? 'atrasada desde' : 'até'} {dataBr(e.fim)}</span>
          </a>
        {/each}
      </div>
    </section>
  {/if}
  {#if docs && docs.lista.length}
    <!-- ART, laudos, licenças vencidos ou vencendo em 30 dias (1.1) -->
    <section class="card">
      <div class="card-titulo">
        Documentos: {docs.vencidos ? `${docs.vencidos} vencido${docs.vencidos === 1 ? '' : 's'}` : ''}{docs.vencidos && docs.vencendo ? ' · ' : ''}{docs.vencendo ? `${docs.vencendo} vence${docs.vencendo === 1 ? '' : 'm'} em 30 dias` : ''}
        <a class="btn btn-sm ml-auto" href="#/documentos">Ver todos</a>
      </div>
      <div class="divide-y divide-borda text-[13px]">
        {#each docs.lista.slice(0, 6) as d (d.id)}
          <a class="flex items-center gap-3 px-4 py-2 hover:bg-superficie-2" href="#/documentos/{d.id}">
            <span class="w-12 shrink-0 text-[12px] text-texto-3">{tipoCurto(d.dados.tipo)}</span>
            <span class="font-medium">{d.dados.titulo}</span>
            <span class="text-[12px] text-texto-3">{deQuem(d)}</span>
            <span class="ml-auto whitespace-nowrap text-[12px]">{dataBr(d.dados.validade)}</span>
            <Badge texto={SITUACAO[d.situacao][0]} tom={SITUACAO[d.situacao][1]} />
          </a>
        {/each}
      </div>
    </section>
  {/if}
  {#if painelOs && (painelOs.hoje || painelOs.atrasadas || painelOs.proximos_7 || painelOs.a_faturar)}
    <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
      <Kpi rotulo="OS de hoje" valor={String(painelOs.hoje)} detalhe={`${painelOs.proximos_7} nos próximos 7 dias`} onclick={() => ir('/os')} />
      <Kpi rotulo="OS atrasadas" valor={String(painelOs.atrasadas)} detalhe="pendentes com a data passada" tom={painelOs.atrasadas ? 'alerta' : 'normal'} onclick={() => ir('/os')} />
      <Kpi rotulo="Concluídas a faturar" valor={moeda(painelOs.a_faturar_valor)} detalhe={`${painelOs.a_faturar} OS · cobrança na 0.6`} />
      <Kpi rotulo="Agenda" valor="Ver" detalhe="todas as OS a fazer" onclick={() => ir('/os')} />
    </div>
  {/if}
  {#if painel && painel.ativos > 0}
    <div class="grid grid-cols-2 gap-3 sm:grid-cols-4">
      <Kpi rotulo="Contratos ativos" valor={String(painel.ativos)} detalhe={painel.a_renovar || painel.a_reajustar ? `${painel.a_renovar} a renovar · ${painel.a_reajustar} reajuste` : 'nada pendente'} tom={painel.a_renovar || painel.a_reajustar ? 'alerta' : 'normal'} onclick={() => ir('/contratos')} />
      <Kpi rotulo="A cobrar (vencidas)" valor={moeda(painel.vencidas_valor)} detalhe={`${painel.vencidas} ${painel.vencidas === 1 ? 'parcela' : 'parcelas'}`} tom={painel.vencidas ? 'alerta' : 'normal'} />
      <Kpi rotulo="Próximos 30 dias" valor={moeda(painel.proximas_valor)} detalhe={`${painel.proximas} ${painel.proximas === 1 ? 'parcela' : 'parcelas'}`} />
      <Kpi rotulo="Orçamentos" valor="Ver" detalhe="os enviados e os aceitos" onclick={() => ir('/orcamentos')} />
    </div>
  {/if}

  <section class="card">
    <div class="card-titulo">Primeiros passos</div>
    <div class="divide-y divide-borda">
      {#each passos as p (p.titulo)}
        <div class="flex items-center gap-3 px-4 py-3">
          <span class="flex h-6 w-6 shrink-0 items-center justify-center rounded-full {p.feito ? 'bg-ok-suave text-ok' : 'bg-superficie-2 text-texto-3'}">
            <Icone nome={p.feito ? 'check' : 'alerta'} tamanho={14} />
          </span>
          <div class="min-w-0 flex-1">
            <div class="text-[13px] font-medium">{p.titulo}</div>
            <div class="truncate text-[12px] text-texto-2">{p.texto}</div>
          </div>
          <a class="btn btn-sm" href={p.link}>{p.acao}</a>
        </div>
      {/each}
    </div>
  </section>

  {#if PROXIMAS.length}<section class="card">
    <div class="card-titulo">Nas próximas versões</div>
    <div class="divide-y divide-borda text-[13px]">
      {#each PROXIMAS as [v, texto] (v)}
        <div class="flex gap-3 px-4 py-2"><span class="w-10 shrink-0 font-mono text-texto-3">{v}</span><span class="text-texto-2">{texto}</span></div>
      {/each}
    </div>
  </section>{/if}
</div>
