<script lang="ts">
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import { chamar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { ir } from '$lib/rota.svelte';
  import { cep as fmtCep, data, mascaraCnpj, mascaraTelefone, ORIGENS, soCnpj } from '$lib/formato';
  import type { ConsultaCnpj, Empresa, Setor } from '$lib/tipos';
  import SeletorMunicipio from './SeletorMunicipio.svelte';
  import FormSetor from './FormSetor.svelte';

  let { aberto = $bindable(false), empresa = null, onsalvo }:
    { aberto?: boolean; empresa?: Empresa | null; onsalvo?: (e: Empresa) => void } = $props();

  const vazio = () => ({
    razao_social: '', nome_fantasia: '', cnpj: '', cidade: '', uf: '', endereco: '', bairro: '', cep: '',
    segmento: '', setor_id: '' as string | number, cliente: true, fornecedor: false,
    cnae: '', porte: '', data_abertura: '', situacao_receita: '', origem: '', telefone: '', email: '', observacoes: '',
  });
  let setores = $state<Setor[]>([]);
  let novoSetor = $state(false);
  function carregarSetores() {
    chamar('setor_listar').then((x) => (setores = x)).catch(() => {});
  }
  let d = $state(vazio());

  // consulta à Receita
  let consultando = $state(false);
  let consulta = $state<ConsultaCnpj | null>(null);
  let erroConsulta = $state<string | null>(null);
  let ultimoConsultado = '';
  let consultadoAgora = $state(false);
  let incluirSocios = $state(true);

  $effect(() => {
    if (aberto) {
      form.limpar();
      consulta = null;
      erroConsulta = null;
      consultadoAgora = false;
      ultimoConsultado = empresa?.cnpj ?? '';
      d = empresa
        ? {
            razao_social: empresa.razao_social, nome_fantasia: empresa.nome_fantasia ?? '', cnpj: mascaraCnpj(empresa.cnpj ?? ''),
            cidade: empresa.cidade ?? '', uf: empresa.uf ?? '', endereco: empresa.endereco ?? '', bairro: empresa.bairro ?? '',
            cep: fmtCep(empresa.cep), segmento: empresa.segmento ?? '', setor_id: empresa.setor_id ?? '', cliente: empresa.cliente ?? true, fornecedor: empresa.fornecedor ?? false,
            cnae: empresa.cnae ?? '', porte: empresa.porte ?? '',
            data_abertura: empresa.data_abertura ?? '', situacao_receita: empresa.situacao_receita ?? '', origem: empresa.origem ?? '',
            telefone: mascaraTelefone(empresa.telefone ?? ''), email: empresa.email ?? '', observacoes: empresa.observacoes ?? '',
          }
        : vazio();
      carregarSetores();
    }
  });

  function digitarCnpj(v: string) {
    d.cnpj = mascaraCnpj(v);
    const dig = soCnpj(d.cnpj);
    // cadastro novo: consulta sozinho ao completar os 14 dígitos
    if (!empresa && dig.length === 14 && dig !== ultimoConsultado) consultar();
    if (dig.length < 14) {
      consulta = null;
      erroConsulta = null;
    }
  }

  async function consultar() {
    const dig = soCnpj(d.cnpj);
    if (dig.length !== 14 || consultando) return;
    ultimoConsultado = dig;
    consultando = true;
    erroConsulta = null;
    try {
      consulta = await chamar('cnpj_consultar', { cnpj: dig });
      const r = consulta.dados;
      // na edição de uma empresa, só substitui o que veio da Receita
      d.razao_social = r.razao_social;
      d.nome_fantasia = r.nome_fantasia ?? d.nome_fantasia;
      d.endereco = r.endereco ?? d.endereco;
      d.bairro = r.bairro ?? d.bairro;
      d.cep = r.cep ? fmtCep(r.cep) : d.cep;
      d.cidade = r.cidade ?? d.cidade;
      d.uf = r.uf ?? d.uf;
      d.cnae = r.cnae ?? '';
      d.porte = r.porte ?? '';
      d.data_abertura = r.data_abertura ?? '';
      d.situacao_receita = r.situacao ?? '';
      if (r.telefone) d.telefone = mascaraTelefone(r.telefone);
      if (r.email) d.email = r.email;
      consultadoAgora = true;
      incluirSocios = !empresa && r.socios.length > 0 && r.socios.length <= 10;
    } catch (e) {
      consulta = null;
      erroConsulta = (e as Error).message;
    } finally {
      consultando = false;
    }
  }

  const form = new Formulario(async () => {
    if (consultando) return;
    const dados = { ...d, setor_id: d.setor_id ? Number(d.setor_id) : null, data_abertura: d.data_abertura || null, consultado_receita: consultadoAgora };
    const r = empresa
      ? await chamar('empresa_editar', { id: empresa.id, dados })
      : await chamar('empresa_criar', { dados });
    // sócios da Receita viram contatos (só no cadastro novo)
    if (!empresa && incluirSocios && consulta?.dados.socios.length) {
      for (const s of consulta.dados.socios) {
        await chamar('contato_salvar', { dados: { empresa_id: r.id, nome: s.nome, cargo: s.qualificacao } }).catch(() => {});
      }
    }
    toast.ok(empresa ? 'Empresa atualizada' : `Empresa ${r.codigo} cadastrada`);
    aberto = false;
    onsalvo?.(r);
  });

  const situacaoOk = $derived(!d.situacao_receita || d.situacao_receita.toUpperCase() === 'ATIVA');
</script>

<FormModal bind:aberto titulo={empresa ? 'Editar empresa' : 'Nova empresa'} largura="max-w-2xl" {form} podeSalvar={!consultando}>
  <Campo rotulo="CNPJ" classe="inteiro" erro={form.de('cnpj', 'CNPJ inválido ou já cadastrado')}
    dica={empresa ? undefined : 'Digite o CNPJ: os dados da Receita Federal são preenchidos automaticamente'}>
    <div class="flex gap-2">
      <input class="input font-mono {form.erro === 'cnpj' ? 'input-erro' : ''}" value={d.cnpj} placeholder="00.000.000/0000-00" autofocus
        oninput={(e) => digitarCnpj((e.target as HTMLInputElement).value)} />
      <button type="button" class="btn shrink-0" disabled={soCnpj(d.cnpj).length !== 14 || consultando} onclick={consultar}>
        {consultando ? 'Consultando…' : empresa ? 'Atualizar pela Receita' : 'Buscar na Receita'}
      </button>
    </div>
  </Campo>

  {#if consultando}
    <div class="inteiro flex items-center gap-2 rounded-[2px] border border-borda bg-superficie-2 px-3 py-2 text-[13px] text-texto-2">
      <span class="inline-block h-3 w-3 animate-spin rounded-full border-2 border-borda-forte border-t-acento"></span>
      Consultando a base da Receita Federal…
    </div>
  {:else if erroConsulta}
    <div class="inteiro rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-[13px] text-alerta">{erroConsulta}</div>
  {:else if consulta}
    {#if consulta.empresa_existente && consulta.empresa_existente.id !== empresa?.id}
      <div class="inteiro rounded-[2px] border border-perigo/30 bg-perigo-suave px-3 py-2 text-[13px] text-perigo">
        Este CNPJ já está cadastrado como <b>{consulta.empresa_existente.nome}</b>.
        <button type="button" class="link ml-1" onclick={() => { aberto = false; ir(`/empresas/${consulta?.empresa_existente?.id}`); }}>Abrir a ficha</button>
      </div>
    {/if}
    <div class="inteiro rounded-[2px] border px-3 py-2.5 text-[12px] leading-relaxed {situacaoOk ? 'border-ok/30 bg-ok-suave' : 'border-perigo/30 bg-perigo-suave'}">
      <div class="mb-1 flex items-center gap-2">
        <Badge texto={consulta.dados.situacao ?? 'Situação não informada'} tom={situacaoOk ? 'verde' : 'vermelho'} />
        <span class="text-texto-2">dados da Receita via {consulta.dados.fonte}</span>
      </div>
      {#if !situacaoOk}<p class="mb-1 font-medium text-perigo">Atenção: empresa com situação “{consulta.dados.situacao}” na Receita desde {data(consulta.dados.data_situacao)}.</p>{/if}
      <div class="text-texto">
        {#if consulta.dados.cnae}<div><span class="text-texto-2">Atividade:</span> {consulta.dados.cnae}</div>{/if}
        <div>
          {#if consulta.dados.data_abertura}<span class="text-texto-2">Aberta em</span> {data(consulta.dados.data_abertura)}{/if}
          {#if consulta.dados.porte} · {consulta.dados.porte}{/if}
          {#if consulta.dados.natureza_juridica} · {consulta.dados.natureza_juridica}{/if}
        </div>
      </div>
      {#if !empresa && consulta.dados.socios.length}
        <label class="mt-1.5 flex items-center gap-2 text-texto">
          <input type="checkbox" bind:checked={incluirSocios} />
          Cadastrar os {consulta.dados.socios.length} sócio(s) como contatos
          <span class="truncate text-texto-3">({consulta.dados.socios.slice(0, 3).map((s) => s.nome).join(', ')}{consulta.dados.socios.length > 3 ? '…' : ''})</span>
        </label>
      {/if}
    </div>
  {/if}

  <Campo rotulo="Razão social" obrigatorio classe="inteiro" erro={form.de('razao_social', 'Obrigatório')}>
    <input class="input {form.erro === 'razao_social' ? 'input-erro' : ''}" bind:value={d.razao_social} />
  </Campo>
  <Campo rotulo="Nome fantasia"><input class="input" bind:value={d.nome_fantasia} /></Campo>
  <Campo rotulo="Setor" erro={form.de('setor_id', 'Escolha da lista')} dica={!d.setor_id && d.segmento ? `Antes: ${d.segmento}` : undefined}>
    <div class="flex gap-1">
      <select class="input" bind:value={d.setor_id}>
        <option value="">—</option>
        {#each setores as st (st.id)}<option value={st.id}>{st.nome}</option>{/each}
      </select>
      <button type="button" class="btn btn-sm shrink-0" title="Cadastrar setor" onclick={() => (novoSetor = true)}>+</button>
    </div>
  </Campo>
  <Campo rotulo="Endereço" classe="inteiro"><input class="input" bind:value={d.endereco} placeholder="Rua, número — complemento" /></Campo>
  <Campo rotulo="Bairro"><input class="input" bind:value={d.bairro} /></Campo>
  <Campo rotulo="CEP" erro={form.de('cep', 'CEP deve ter 8 dígitos')}>
    <input class="input font-mono" bind:value={d.cep} placeholder="00000-000" maxlength="9" />
  </Campo>
  <Campo rotulo="Cidade / UF" erro={form.erro === 'cidade' || form.erro === 'uf' ? 'Escolha a cidade na lista' : undefined}>
    <SeletorMunicipio bind:cidade={d.cidade} bind:uf={d.uf} erro={form.erro === 'cidade' || form.erro === 'uf'} />
  </Campo>
  <Campo rotulo="Telefone">
    <input class="input" value={d.telefone} oninput={(e) => (d.telefone = mascaraTelefone((e.target as HTMLInputElement).value))} />
  </Campo>
  <Campo rotulo="E-mail" erro={form.de('email', 'E-mail inválido')}>
    <input class="input {form.erro === 'email' ? 'input-erro' : ''}" type="email" bind:value={d.email} />
  </Campo>
  <Campo rotulo="Origem do contato">
    <select class="input" bind:value={d.origem}>
      <option value="">—</option>
      {#each Object.entries(ORIGENS) as [k, v] (k)}<option value={k}>{v}</option>{/each}
    </select>
  </Campo>
  <div class="flex items-center gap-4 self-end pb-1 text-[13px]">
    <label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={d.cliente} /> Cliente</label>
    <label class="flex items-center gap-1.5"><input type="checkbox" bind:checked={d.fornecedor} /> Fornecedor (contas a pagar)</label>
  </div>
  <Campo rotulo="Observações" classe="inteiro"><textarea class="input" rows="2" bind:value={d.observacoes}></textarea></Campo>
</FormModal>

<FormSetor bind:aberto={novoSetor} onsalvo={(st) => { carregarSetores(); d.setor_id = st.id; }} />
