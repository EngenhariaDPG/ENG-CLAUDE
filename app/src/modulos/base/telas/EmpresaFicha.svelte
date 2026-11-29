<script lang="ts">
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { ir, rota } from '$lib/rota.svelte';
  import type { Contato, FichaEmpresa, Tarefa } from '$lib/tipos';
  import {
    cep, cnpj, data, dataHora, ESTAGIOS, moeda, nomeEmpresa, ORIGENS, rotulo, STATUS_PROPOSTA, telefone,
    TIPO_ATIVIDADE, tom,
  } from '$lib/formato';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { abrirNoErp, erpLigado, fichaNoErp } from '../../crm/erp';
  import CabecalhoFicha from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import Icone from '$lib/ui/Icone.svelte';
  import FormEmpresa from '../FormEmpresa.svelte';
  import FormContato from '../FormContato.svelte';
  import FormAtividade from '../../crm/FormAtividade.svelte';
  import FormOportunidade from '../../crm/FormOportunidade.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import ListaTarefas from '../ListaTarefas.svelte';
  import FormTarefa from '../FormTarefa.svelte';
  import RaioX from '../../prospeccao/RaioX.svelte';
  import CarteiraDaEmpresa from '../../crm/CarteiraDaEmpresa.svelte';
  import ContratosDoErp from '../../crm/ContratosDoErp.svelte';
  import type { Progresso, RaioXGravado } from '$lib/tipos';
  import { onDestroy } from 'svelte';

  let { id }: { id: number } = $props();

  let f = $state<FichaEmpresa | null>(null);
  let aba = $state(rota.consulta.get('aba') ?? 'resumo');
  let editar = $state(false);
  let novoContato = $state(false);
  let contatoSel = $state<Contato | null>(null);
  let novaAtividade = $state(false);
  let novaOp = $state(false);
  let confirmarArquivo = $state(false);
  let tarefas = $state<Tarefa[]>([]);
  let novaTarefa = $state(false);
  // 2.44: com o Eng ERP ligado, o menu "…" leva à ficha do cliente lá e a carteira mostra os contratos de lá
  let comErp = $state(false);
  onMount(async () => (comErp = await erpLigado()));

  // ---- Raio-X (pesquisa na internet + regras + IA, em segundo plano)
  let raio = $state<RaioXGravado | null>(null);
  let tarefaRaio = $state<Progresso | null>(null);
  let timerRaio: ReturnType<typeof setTimeout> | undefined;
  onDestroy(() => clearTimeout(timerRaio));
  async function carregarRaio(avisar = false) {
    clearTimeout(timerRaio);
    try {
      const r = await chamar('raio_x_empresa', { id });
      raio = r.raio_x;
      tarefaRaio = r.tarefa;
      if (r.tarefa.ativo) timerRaio = setTimeout(() => carregarRaio(true), 1500);
      else if (avisar && r.tarefa.erro) tratarErro(new Error(r.tarefa.erro));
    } catch {
      /* sem raio-x */
    }
  }
  async function gerarRaio(ia: boolean) {
    const r = await executar('raio_x_empresa_gerar', { id, ia });
    if (r) {
      tarefaRaio = r.tarefa;
      carregarRaio(true);
    }
  }

  let sancoes = $state<string[]>([]);
  async function carregar() {
    try {
      carregarRaio();
      f = await chamar('empresa_ficha', { id });
      tarefas = await chamar('tarefa_listar', { filtro: { empresa_id: id, estado: 'pendente' } });
      // [F10-R01] as sanções em vigor no CEIS e no CNEP (vazio sem a base importada)
      sancoes = f.empresa.cnpj ? await chamar('bases_sancoes', { cnpj: f.empresa.cnpj }).catch(() => []) : [];
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  $effect(() =>
    aoNovo(() => {
      if (aba === 'contatos') { contatoSel = null; novoContato = true; }
      else if (aba === 'oportunidades') novaOp = true;
      else novaAtividade = true;
    }),
  );

  async function arquivar(arquivar: boolean) {
    if (await executar('empresa_arquivar', { id, arquivar }, arquivar ? 'Empresa arquivada' : 'Empresa reativada')) carregar();
  }
  async function concluirAtividade(aid: number) {
    if (await executar('atividade_concluir', { id: aid })) carregar();
  }
  async function removerContato(c: Contato) {
    if (await executar('contato_arquivar', { id: c.id }, 'Contato removido')) carregar();
  }
  const abertas = $derived(f ? f.oportunidades.filter((o) => o.estagio !== 'ganha' && o.estagio !== 'perdida') : []);
  const ganhas = $derived(f ? f.oportunidades.filter((o) => o.estagio === 'ganha') : []);
  const vendido = $derived(ganhas.reduce((s, o) => s + Number(o.valor_estimado), 0));
</script>

<div class="w-full px-6 py-5">
  {#if !f}
    <Carregando />
  {:else}
    {@const e = f.empresa}
    <!-- 2.43 (F4-R06): o cabeçalho comum das fichas; as ações de antes continuam (Arquivar e Reativar
         foram para o menu "…", Editar e Registrar atividade ficam à vista) -->
    <CabecalhoFicha caminho={[{ rotulo: 'Empresas', href: '#/empresas' }, { rotulo: nomeEmpresa(e) }]}
      codigo={e.codigo} titulo={nomeEmpresa(e)} situacao={e.arquivado_em ? { texto: 'Arquivada', tom: 'cinza' } : undefined}
      principal={{ rotulo: 'Nova oportunidade', acao: () => (novaOp = true) }}
      acoes={[
        // 2.44 (F5-R07): com o Eng ERP ligado, a ficha do mesmo cliente lá
        ...(comErp ? [{ rotulo: 'Abrir no Eng ERP', acao: () => abrirNoErp(fichaNoErp(e.id)) }] : []),
        e.arquivado_em ? { rotulo: 'Reativar a empresa', acao: () => arquivar(false) } : { rotulo: 'Arquivar a empresa', perigo: true, acao: () => (confirmarArquivo = true) },
      ]}>
      {#snippet detalhe()}
        {#if e.nome_fantasia}<span>{e.razao_social}</span>{/if}
        {#if e.cnpj}<span class="font-mono">CNPJ {cnpj(e.cnpj)}</span>{/if}
        {#if e.cidade}<span>{e.cidade}{e.uf ? '/' + e.uf : ''}</span>{/if}
      {/snippet}
      {#snippet botoes()}
        <button class="btn" onclick={() => (editar = true)}><Icone nome="editar" tamanho={14} />Editar</button>
        <button class="btn" onclick={() => (novaAtividade = true)}>Registrar atividade</button>
      {/snippet}
    </CabecalhoFicha>

    {#if sancoes.length}
      <!-- [F10-R01] a empresa punida: o aviso em vermelho antes de tudo -->
      <div class="mb-4 rounded-[2px] border border-perigo/30 bg-perigo-suave px-4 py-3 t-texto" data-sancoes>
        <div class="font-semibold text-perigo">Empresa punida: confira antes de fechar</div>
        <ul class="mt-1 list-disc pl-5 t-legenda">
          {#each sancoes as s (s)}<li>{s}</li>{/each}
        </ul>
        <p class="mt-1 t-legenda text-texto-3">Fonte: CEIS e CNEP da CGU (Configurações → Bases públicas).</p>
      </div>
    {/if}

    <div class="grid gap-4 lg:grid-cols-[1fr_340px]">
      <div class="card min-w-0">
        <div class="px-2">
          <Abas bind:atual={aba} abas={[
            { id: 'resumo', rotulo: 'Resumo' },
            { id: 'raiox', rotulo: 'Raio-X' },
            { id: 'contatos', rotulo: 'Contatos', contagem: f.contatos.length },
            { id: 'oportunidades', rotulo: 'Oportunidades', contagem: f.oportunidades.length },
            { id: 'propostas', rotulo: 'Propostas', contagem: f.propostas.length },
            { id: 'carteira', rotulo: 'Carteira' },
          ]} />
        </div>

        {#if aba === 'resumo'}
          <div class="grid gap-x-8 gap-y-3 p-4 t-texto sm:grid-cols-2">
            <div><span class="rotulo">Razão social</span>{e.razao_social}</div>
            <div><span class="rotulo">Segmento</span>{e.segmento ?? '—'}</div>
            <div class="sm:col-span-2">
              <span class="rotulo">Endereço</span>
              {#if e.endereco || e.cidade}
                {[e.endereco, e.bairro].filter(Boolean).join(' — ')}{e.endereco ? ' · ' : ''}{e.cidade ?? ''}{e.uf ? '/' + e.uf : ''}{e.cep ? ' · CEP ' + cep(e.cep) : ''}
              {:else}—{/if}
            </div>
            {#if e.cnae}<div class="sm:col-span-2"><span class="rotulo">Atividade principal (CNAE)</span>{e.cnae}</div>{/if}
            {#if e.situacao_receita}
              <div>
                <span class="rotulo">Situação na Receita</span>
                <Badge texto={e.situacao_receita} tom={e.situacao_receita.toUpperCase() === 'ATIVA' ? 'verde' : 'vermelho'} />
                {#if e.consultado_receita_em}<span class="ml-1 t-legenda text-texto-3">consultado em {data(e.consultado_receita_em)}</span>{/if}
              </div>
              <div><span class="rotulo">Abertura · porte</span>{data(e.data_abertura)}{e.porte ? ' · ' + e.porte : ''}</div>
            {/if}
            <div><span class="rotulo">Telefone</span>{telefone(e.telefone) || '—'}</div>
            <div><span class="rotulo">E-mail</span>{#if e.email}<a class="link" href="mailto:{e.email}">{e.email}</a>{:else}—{/if}</div>
            <div><span class="rotulo">Origem</span>{rotulo(ORIGENS, e.origem)}</div>
            <div><span class="rotulo">Cadastrada em</span>{data(e.criado_em)}</div>
            {#if e.observacoes}<div class="sm:col-span-2"><span class="rotulo">Observações</span><p class="whitespace-pre-line">{e.observacoes}</p></div>{/if}
          </div>
          <div class="grid grid-cols-3 border-t border-borda text-center">
            <div class="border-r border-borda p-3"><div class="t-pagina font-semibold">{abertas.length}</div><div class="sub">oportunidades abertas</div></div>
            <div class="border-r border-borda p-3"><div class="t-pagina font-semibold">{ganhas.length}</div><div class="sub">vendas fechadas</div></div>
            <div class="p-3"><div class="t-pagina font-semibold">{moeda(vendido)}</div><div class="sub">vendido</div></div>
          </div>
        {:else if aba === 'contatos'}
          <div class="flex justify-end p-3"><button class="btn btn-sm" onclick={() => { contatoSel = null; novoContato = true; }}>Novo contato</button></div>
          <table class="tabela">
            <thead><tr><th>Nome</th><th>Cargo</th><th>Telefone</th><th>WhatsApp</th><th>E-mail</th><th></th></tr></thead>
            <tbody>
              {#each f.contatos as c (c.id)}
                <tr>
                  <td class="font-medium">{c.nome}{#if c.principal}<span class="ml-1.5"><Badge texto="principal" tom="azul" /></span>{/if}</td>
                  <td>{c.cargo ?? '—'}</td>
                  <td class="whitespace-nowrap">{telefone(c.telefone) || '—'}</td>
                  <td class="whitespace-nowrap">{#if c.whatsapp}<a class="link" href="https://wa.me/55{c.whatsapp.replace(/\D/g, '')}" target="_blank" rel="noreferrer">{telefone(c.whatsapp)}</a>{:else}—{/if}</td>
                  <td>{c.email ?? '—'}</td>
                  <td class="num">
                    <button class="btn btn-fantasma btn-sm" onclick={() => { contatoSel = c; novoContato = true; }}>Editar</button>
                    <button class="btn btn-fantasma btn-sm text-perigo" onclick={() => removerContato(c)}>Remover</button>
                  </td>
                </tr>
              {:else}
                <tr><td colspan="6" class="py-6 text-center text-texto-3">Nenhum contato. <button class="link" onclick={() => (novoContato = true)}>Adicionar</button></td></tr>
              {/each}
            </tbody>
          </table>
        {:else if aba === 'oportunidades'}
          <table class="tabela">
            <thead><tr><th>Oportunidade</th><th>Estágio</th><th>Próximo passo</th><th class="num">Valor</th></tr></thead>
            <tbody>
              {#each f.oportunidades as o (o.id)}
                <tr class="clicavel" onclick={() => ir(`/oportunidades/${o.id}`)}>
                  <td><div class="font-medium">{o.titulo}</div><div class="t-legenda text-texto-3">{o.codigo}{o.servico_nome ? ' · ' + o.servico_nome : ''}</div></td>
                  <td><Badge texto={rotulo(ESTAGIOS, o.estagio)} tom={tom(o.estagio)} /></td>
                  <td>{data(o.proxima_atividade_em)}</td>
                  <td class="num">{moeda(o.valor_estimado)}</td>
                </tr>
              {:else}
                <tr><td colspan="4" class="py-6 text-center text-texto-3">Nenhuma oportunidade. <button class="link" onclick={() => (novaOp = true)}>Criar</button></td></tr>
              {/each}
            </tbody>
          </table>
        {:else if aba === 'propostas'}
          <table class="tabela">
            <thead><tr><th>Proposta</th><th>Status</th><th>Validade</th><th class="num">Total</th></tr></thead>
            <tbody>
              {#each f.propostas as p (p.id)}
                <tr class="clicavel" onclick={() => ir(`/propostas/${p.id}`)}>
                  <td><div class="font-medium">{p.codigo} Rev.{p.revisao}</div><div class="t-legenda text-texto-3">{p.titulo}</div></td>
                  <td><Badge texto={rotulo(STATUS_PROPOSTA, p.status)} tom={tom(p.status)} /></td>
                  <td>{data(p.validade)}</td>
                  <td class="num">{moeda(p.total)}</td>
                </tr>
              {:else}
                <tr><td colspan="4" class="py-6 text-center text-texto-3">Nenhuma proposta. Crie a partir de uma oportunidade.</td></tr>
              {/each}
            </tbody>
          </table>
        {:else if aba === 'carteira'}
          <ContratosDoErp empresaId={f.empresa.id} />
          <CarteiraDaEmpresa empresaId={f.empresa.id} />
        {:else if aba === 'raiox'}
          <div class="p-3">
            <RaioX {raio} gerando={!!tarefaRaio?.ativo} etapa={tarefaRaio?.etapa} ongerar={gerarRaio} />
            <p class="mt-2 px-1 t-legenda text-texto-3">“Gerar” pesquisa a empresa no site, na busca, no Google Maps, no CNES (saúde), no que se pesquisa sobre ela, nas licitações ganhas (PNCP), no BNDES, no Diário de Justiça, nas bases públicas importadas (PGFN, SIF, Semad) e, se ligado, no Instagram e no Facebook; junta com os dados da Receita e o que já existe no Eng e mostra do que ela precisa, com as evidências. Leva de alguns segundos a 3 minutos.</p>
          </div>
        {/if}
      </div>

      <div class="flex flex-col gap-4 self-start">
      <aside class="card">
        <div class="card-titulo">Tarefas <button class="btn btn-sm" onclick={() => (novaTarefa = true)}>Nova</button></div>
        <ListaTarefas {tarefas} onmudou={carregar} compacto vazio="Nada pendente com esta empresa." />
      </aside>
      <aside class="card">
        <div class="card-titulo">Histórico <button class="btn btn-sm" onclick={() => (novaAtividade = true)}>Registrar</button></div>
        <ol class="max-h-[70vh] overflow-y-auto px-4 py-2">
          {#each f.timeline as a (a.id)}
            <li class="relative border-l border-borda py-2 pl-4">
              <span class="absolute top-3 -left-[5px] h-2.5 w-2.5 rounded-full border-2 border-superficie {a.concluida ? 'bg-texto-3' : 'bg-alerta'}"></span>
              <div class="flex items-center gap-1.5 t-legenda text-texto-3">
                <span class="font-medium text-texto-2">{rotulo(TIPO_ATIVIDADE, a.tipo)}</span> · {dataHora(a.data)}
                {#if a.oportunidade_codigo}· <a class="link" href="#/oportunidades/{a.oportunidade_id}">{a.oportunidade_codigo}</a>{/if}
              </div>
              <p class="t-texto whitespace-pre-line">{a.descricao}</p>
              {#if !a.concluida}<button class="link t-legenda" onclick={() => concluirAtividade(a.id)}>Marcar como feita</button>{/if}
            </li>
          {:else}
            <li class="py-6 text-center t-texto text-texto-3">Sem interações registradas.</li>
          {/each}
        </ol>
      </aside>
      </div>
    </div>

    <FormTarefa bind:aberto={novaTarefa} empresaId={e.id} empresaNome={nomeEmpresa(e)} onsalvo={carregar} />
    <FormEmpresa bind:aberto={editar} empresa={e} onsalvo={carregar} />
    <FormContato bind:aberto={novoContato} empresaId={e.id} contato={contatoSel} onsalvo={carregar} />
    <FormAtividade bind:aberto={novaAtividade} empresaId={e.id} onsalvo={carregar} />
    <FormOportunidade bind:aberto={novaOp} empresaId={e.id} empresaNome={nomeEmpresa(e)} onsalvo={(o) => ir(`/oportunidades/${o.id}`)} />
    <Confirmar bind:aberto={confirmarArquivo} titulo="Arquivar empresa?" perigo rotulo="Arquivar"
      texto="A empresa some das listas, mas nada é apagado. Você pode reativá-la depois." onconfirmar={() => arquivar(true)} />
  {/if}
</div>

