<script lang="ts">
  // Cadastro de um cliente ou fornecedor (`id` vazio = novo). Com o CNPJ, "Buscar na Receita"
  // preenche os dados públicos (confira antes de salvar). As regras ficam no servidor
  // (`eng-erp-cadastro`, `parceiro::conferir`): aqui só o formulário e a lista de contatos.
  import { onMount, untrack } from 'svelte';
  import { chamar, executar, tratarErro } from '../api';
  import type { Contato, DadosParceiro, Parceiro } from '../gerado/api';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { cep as fmtCep, mascaraCnpj, mascaraTelefone } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import DocumentosDe from '../ui/DocumentosDe.svelte';
  import ProjetosDoCliente from '../ui/ProjetosDoCliente.svelte';

  let { id }: { id?: number } = $props();

  const VAZIO: DadosParceiro = {
    tipo_pessoa: 'pj', documento: null, nome: '', nome_fantasia: null, cliente: true, fornecedor: false,
    telefone: null, email: null, endereco: null, bairro: null, cidade: null, uf: null, cep: null,
    observacoes: null, situacao_receita: null, contatos: [],
  };
  let p = $state<Parceiro | null>(null);
  // a tela é recriada a cada caminho (`{#key}` no App), então o `id` não muda depois de aberta
  let d = $state<DadosParceiro | null>(untrack(() => id) ? null : structuredClone(VAZIO));
  let consultando = $state(false);
  let jaCadastrado = $state<[number, string] | null>(null);
  let confirmarArquivo = $state(false);

  onMount(async () => {
    if (!id) return;
    try {
      p = await chamar('parceiro_ver', { id });
      d = $state.snapshot(p.dados);
    } catch (e) {
      tratarErro(e);
    }
  });

  const form = new Formulario(async () => {
    if (!d) return;
    const salvo = await chamar('parceiro_salvar', { id: id ?? null, dados: d });
    toast.ok(id ? 'Cadastro salvo' : 'Cadastro criado');
    if (!id) ir(`/clientes/${salvo.id}`);
    else {
      p = salvo;
      d = $state.snapshot(salvo.dados);
    }
  });
  const erro = (campo: string) => form.de(campo, 'Confira este campo');

  /** Consulta o CNPJ na Receita e preenche o que veio (mantém os contatos e o papel). */
  async function buscarNaReceita() {
    if (!d?.documento) return;
    consultando = true;
    jaCadastrado = null;
    try {
      const r = await chamar('parceiro_consultar_cnpj', { cnpj: d.documento });
      const s = r.sugestao;
      d = {
        ...s,
        telefone: s.telefone ? mascaraTelefone(s.telefone) : null,
        cliente: d.cliente,
        fornecedor: d.fornecedor,
        contatos: d.contatos,
        observacoes: d.observacoes,
      };
      if (r.ja_cadastrado && r.ja_cadastrado[0] !== id) jaCadastrado = r.ja_cadastrado;
      toast.ok(`Dados da Receita (${r.receita.fonte}) preenchidos: confira e salve`);
    } catch (e) {
      tratarErro(e);
    } finally {
      consultando = false;
    }
  }

  function novoContato() {
    d?.contatos.push({ id: null, nome: '', cargo: null, telefone: null, email: null, principal: !d.contatos.length });
  }
  function principal(c: Contato) {
    d?.contatos.forEach((x) => (x.principal = x === c));
  }

  async function arquivar() {
    if (!p) return;
    const r = await executar('parceiro_arquivar', { id: p.id, arquivar: !p.arquivado_em }, p.arquivado_em ? 'Cadastro reativado' : 'Cadastro arquivado');
    if (r) p = r;
  }
</script>

<div class="w-full px-6 py-5">
  <div class="mb-3 flex items-center gap-3">
    <a class="link text-[13px]" href="#/clientes">← Clientes e fornecedores</a>
    {#if p?.arquivado_em}<span class="text-[12px] text-alerta">arquivado</span>{/if}
  </div>
  <h1 class="mb-4 text-lg font-semibold">{id ? (p?.dados.nome_fantasia ?? p?.dados.nome ?? 'Cadastro') : 'Novo cliente ou fornecedor'}</h1>
  {#if !d}
    <Carregando />
  {:else}
    <form class="card" onsubmit={(e) => { e.preventDefault(); form.enviar(); }}>
      <div class="grade-form p-4">
        <Campo rotulo="Tipo">
          <select class="input" bind:value={d.tipo_pessoa}>
            <option value="pj">Empresa (CNPJ)</option><option value="pf">Pessoa (CPF)</option>
          </select>
        </Campo>
        <Campo rotulo={d.tipo_pessoa === 'pj' ? 'CNPJ' : 'CPF'} erro={erro('documento')}>
          <div class="flex gap-2">
            <input class="input" value={d.documento ? (d.tipo_pessoa === 'pj' ? mascaraCnpj(d.documento) : d.documento) : ''}
              oninput={(e) => d && (d.documento = e.currentTarget.value || null)} />
            {#if d.tipo_pessoa === 'pj'}
              <button type="button" class="btn shrink-0" disabled={consultando || !d.documento} onclick={buscarNaReceita}>{consultando ? 'Buscando…' : 'Buscar na Receita'}</button>
            {/if}
          </div>
        </Campo>
        {#if jaCadastrado}
          <div class="inteiro rounded-[2px] border border-alerta/25 bg-alerta-suave px-3 py-2 text-[12px] text-alerta">
            Esse CNPJ já está cadastrado: <a class="link" href={`#/clientes/${jaCadastrado[0]}`}>{jaCadastrado[1]}</a>.
          </div>
        {/if}
        {#if d.situacao_receita && d.situacao_receita !== 'ATIVA'}
          <div class="inteiro rounded-[2px] border border-perigo/25 bg-perigo-suave px-3 py-2 text-[12px] text-perigo">Situação na Receita: {d.situacao_receita}.</div>
        {/if}
        <Campo rotulo={d.tipo_pessoa === 'pj' ? 'Razão social' : 'Nome completo'} obrigatorio erro={erro('nome')} classe="inteiro"><input class="input" bind:value={d.nome} /></Campo>
        {#if d.tipo_pessoa === 'pj'}<Campo rotulo="Nome fantasia"><input class="input" bind:value={d.nome_fantasia} /></Campo>{/if}
        <Campo rotulo="Papel" erro={erro('cliente')}>
          <div class="flex gap-4 pt-1.5">
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={d.cliente} /> Cliente</label>
            <label class="flex items-center gap-2"><input type="checkbox" bind:checked={d.fornecedor} /> Fornecedor</label>
          </div>
        </Campo>
        <Campo rotulo="Telefone"><input class="input" value={d.telefone ?? ''} oninput={(e) => d && (d.telefone = mascaraTelefone(e.currentTarget.value) || null)} /></Campo>
        <Campo rotulo="E-mail" erro={erro('email')}><input class="input" type="email" bind:value={d.email} /></Campo>
        <Campo rotulo="Endereço" classe="inteiro"><input class="input" bind:value={d.endereco} /></Campo>
        <Campo rotulo="Bairro"><input class="input" bind:value={d.bairro} /></Campo>
        <Campo rotulo="CEP" erro={erro('cep')}><input class="input w-36" value={d.cep ? fmtCep(d.cep) : ''} oninput={(e) => d && (d.cep = e.currentTarget.value || null)} /></Campo>
        <Campo rotulo="Cidade"><input class="input" bind:value={d.cidade} /></Campo>
        <Campo rotulo="UF" erro={erro('uf')}><input class="input w-20 uppercase" maxlength="2" bind:value={d.uf} /></Campo>
        <Campo rotulo="Observações" classe="inteiro"><textarea class="input" rows="2" bind:value={d.observacoes}></textarea></Campo>
      </div>

      <div class="flex items-center border-t border-borda px-4 pt-3">
        <span class="text-[12px] font-medium tracking-wide text-texto-3 uppercase">Contatos</span>
        <button type="button" class="btn btn-sm ml-auto" onclick={novoContato}>+ Contato</button>
      </div>
      <div class="space-y-2 p-4">
        {#if !d.contatos.length}<p class="text-[12px] text-texto-3">Nenhum contato. Quem recebe as propostas e acompanha as visitas?</p>{/if}
        {#each d.contatos as c, i (i)}
          <div class="grid items-center gap-2 sm:grid-cols-[1.2fr_1fr_1fr_1.3fr_auto_auto]">
            <input class="input" placeholder="Nome" bind:value={c.nome} aria-label="Nome do contato" />
            <input class="input" placeholder="Cargo" bind:value={c.cargo} aria-label="Cargo" />
            <input class="input" placeholder="Telefone" value={c.telefone ?? ''} oninput={(e) => (c.telefone = mascaraTelefone(e.currentTarget.value) || null)} aria-label="Telefone do contato" />
            <input class="input" placeholder="E-mail" bind:value={c.email} aria-label="E-mail do contato" />
            <label class="flex items-center gap-1 text-[12px] text-texto-2" title="Contato principal"><input type="radio" name="principal" checked={c.principal} onchange={() => principal(c)} /> principal</label>
            <button type="button" class="btn btn-fantasma btn-sm" title="Tirar da lista" onclick={() => d?.contatos.splice(i, 1)}>×</button>
          </div>
        {/each}
        {#if form.erro === 'contatos'}<p class="text-[12px] text-perigo">Confira os contatos.</p>{/if}
      </div>

      <div class="flex items-center gap-2 border-t border-borda p-3">
        {#if p}<button type="button" class="btn btn-fantasma" onclick={() => (p?.arquivado_em ? arquivar() : (confirmarArquivo = true))}>{p.arquivado_em ? 'Reativar' : 'Arquivar'}</button>{/if}
        <button class="btn btn-primario ml-auto" disabled={form.salvando}>{form.salvando ? 'Salvando…' : 'Salvar'}</button>
      </div>
    </form>
    <!-- os documentos dele: ART, laudos, projetos, o assinado (GED, 1.1) -->
    <!-- cliente → projeto (1.2): os projetos dele -->
    {#if p}<div class="mt-4"><ProjetosDoCliente cliente={p.id} /></div>{/if}
    {#if p}<div class="mt-4"><DocumentosDe alvo="parceiro" id={p.id} nome={p.dados.nome} /></div>{/if}
  {/if}
</div>
<Confirmar bind:aberto={confirmarArquivo} titulo="Arquivar o cadastro?" texto="Ele sai das listas, mas nada é apagado: dá para ver em “Ver arquivados” e reativar quando quiser." rotulo="Arquivar" onconfirmar={arquivar} />
