<script lang="ts">
  // Os dados de um cliente ou fornecedor: o formulário (`id` vazio = novo). Desde a 1.5 (F3-R04) é a
  // aba Dados da ficha do cliente, e o cadastro novo abre direto nele. Com o CNPJ, "Buscar na Receita"
  // preenche os dados públicos (confira antes de salvar). No cadastro novo, o aviso de repetido
  // (F3-R05) mostra os cadastros com o mesmo nome ou CNPJ; ele não impede salvar. As regras ficam no
  // servidor (`eng-erp-cadastro`, `parceiro::conferir`).
  import { onMount, untrack } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { Contato, DadosParceiro, Parceiro, Parecido } from '../../gerado/api';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { cep as fmtCep, mascaraCnpj, mascaraTelefone } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  // `inicial`: o cadastro já carregado pela ficha; `onsalvo`: avisa a ficha depois de gravar
  let { id, inicial = null, onsalvo }: { id?: number; inicial?: Parceiro | null; onsalvo?: (p: Parceiro) => void } = $props();

  const VAZIO: DadosParceiro = {
    tipo_pessoa: 'pj', documento: null, nome: '', nome_fantasia: null, cliente: true, fornecedor: false,
    telefone: null, email: null, endereco: null, bairro: null, cidade: null, uf: null, cep: null,
    observacoes: null, situacao_receita: null, contatos: [],
  };
  let p = $state<Parceiro | null>(untrack(() => inicial));
  // a tela é recriada a cada caminho (`{#key}` no App), então o `id` não muda depois de aberta
  let d = $state<DadosParceiro | null>(untrack(() => (inicial ? $state.snapshot(inicial.dados) : id ? null : structuredClone(VAZIO))));
  let consultando = $state(false);
  let jaCadastrado = $state<[number, string] | null>(null);

  onMount(async () => {
    if (!id || p) return;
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
      onsalvo?.(salvo);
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

  // ---------------------------------------------------------------- aviso de repetido (F3-R05)
  let parecidos = $state<Parecido[]>([]);
  /** No cadastro novo, procura os parecidos quando o usuário sai do nome ou do CNPJ. */
  async function procurarParecidos() {
    if (id || !d || (!d.nome.trim() && !d.documento)) return;
    try {
      parecidos = await chamar('parceiro_parecidos', { nome: d.nome, documento: d.documento });
    } catch {
      parecidos = [];
    }
  }
</script>

<div>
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
              oninput={(e) => d && (d.documento = e.currentTarget.value || null)} onblur={procurarParecidos} />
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
        <Campo rotulo={d.tipo_pessoa === 'pj' ? 'Razão social' : 'Nome completo'} obrigatorio erro={erro('nome')} classe="inteiro"><input class="input" bind:value={d.nome} onblur={procurarParecidos} /></Campo>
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

      {#if parecidos.length}
        <div class="mx-3 mt-3 rounded-[2px] border border-alerta/25 bg-alerta-suave px-3 py-2 text-[12px]" data-parecidos>
          <div class="font-medium text-alerta">Já existe um cadastro parecido. Confira antes de criar outro:</div>
          {#each parecidos as x (x.id)}
            <div class="mt-1 flex items-center gap-2">
              <span>{x.nome}{x.cidade ? ` · ${x.cidade}` : ''} <span class="text-texto-3">({x.motivo === 'documento' ? 'mesmo CNPJ/CPF' : 'mesmo nome'})</span></span>
              <a class="btn btn-sm ml-auto" href={`#/clientes/${x.id}`}>Abrir o que já existe</a>
            </div>
          {/each}
        </div>
      {/if}
      <div class="flex items-center gap-2 border-t border-borda p-3">
        <button class="btn btn-primario ml-auto" disabled={form.salvando}>{form.salvando ? 'Salvando…' : 'Salvar'}</button>
      </div>
    </form>
  {/if}
</div>
