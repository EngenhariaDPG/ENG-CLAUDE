<script lang="ts">
  import CampoValor from '$lib/ui/CampoValor.svelte';
  import { onMount, tick } from 'svelte';
  import { rota } from '$lib/rota.svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { ConsultaCnpj, Escritorio, StatusSistema } from '$lib/tipos';
  import { mascaraCnpj, mascaraTelefone, soCnpj } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import ConfigIa from '../ConfigIa.svelte';
  import QuadroLigado from '../QuadroLigado.svelte';
  import ConfigIntegracao from '../ConfigIntegracao.svelte';
  import ConfigReceita from '../../prospeccao/ConfigReceita.svelte';
  import ConfigCampanhas from '../../prospeccao/ConfigCampanhas.svelte';
  import ConfigBasesPublicas from '../../prospeccao/ConfigBasesPublicas.svelte';
  import ConfigSistema from '../ConfigSistema.svelte';
  import ConfigComercial from '../../crm/ConfigComercial.svelte';
  import ConfigEmail from '../../prospeccao/ConfigEmail.svelte';
  import ConfigMensagens from '../../prospeccao/ConfigMensagens.svelte';
  import ConfigTreino from '../../prospeccao/ConfigTreino.svelte';
  import ConfigValidacao from '../../prospeccao/ConfigValidacao.svelte';

  let { status, onalterado }: { status: StatusSistema; onalterado: () => void } = $props();

  let esc = $state<Escritorio | null>(null);
  let erro = $state<string | undefined>();
  let con = $state({
    host: status.conexao?.host ?? '127.0.0.1', porta: status.conexao?.porta ?? 5432,
    usuario: status.conexao?.usuario ?? 'postgres', senha: '', banco: status.conexao?.banco ?? 'eng',
  });
  let pasta = $state(status.pasta_arquivos);

  onMount(async () => {
    const secao = rota.consulta.get('secao');
    if (secao) tick().then(() => setTimeout(() => document.getElementById(secao)?.scrollIntoView(), 300));
    try {
      const e = await chamar('escritorio_ver');
      esc = { ...e, cnpj: mascaraCnpj(e.cnpj ?? ''), telefone: mascaraTelefone(e.telefone ?? '') };
    } catch (e) {
      tratarErro(e);
    }
  });

  let buscandoCnpj = $state(false);
  async function buscarCnpj() {
    if (!esc) return;
    buscandoCnpj = true;
    try {
      const r = (await chamar('cnpj_consultar', { cnpj: soCnpj(esc.cnpj) })).dados;
      esc.razao_social = r.razao_social;
      esc.nome_fantasia = r.nome_fantasia ?? esc.nome_fantasia;
      esc.endereco = [r.endereco, r.bairro].filter(Boolean).join(' — ') || esc.endereco;
      esc.cidade = r.cidade ?? esc.cidade;
      esc.uf = r.uf ?? esc.uf;
      if (r.telefone) esc.telefone = mascaraTelefone(r.telefone);
      if (r.email) esc.email = r.email;
      toast.ok(`Dados preenchidos pela Receita (${r.fonte}). Confira e salve.`);
    } catch (e) {
      tratarErro(e);
    } finally {
      buscandoCnpj = false;
    }
  }

  async function salvarEscritorio() {
    if (!esc) return;
    try {
      await chamar('escritorio_salvar', { dados: esc });
      erro = undefined;
      toast.ok('Dados do escritório salvos');
    } catch (e) {
      erro = tratarErro(e);
    }
  }
  async function salvarConexao() {
    if (await executar('sistema_configurar', { conexao: { ...con, porta: Number(con.porta) }, pasta_arquivos: pasta }, 'Conexão atualizada')) onalterado();
  }
</script>

<div class="w-full px-6 py-5">
  <h1 class="titulo-pagina mb-2">Configurações</h1>
  <nav class="mb-4 flex flex-wrap gap-3 text-[12px]">
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('sistema')?.scrollIntoView({ behavior: 'smooth' }); }}>Sistema e backup</a>
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('email')?.scrollIntoView({ behavior: 'smooth' }); }}>E-mail</a>
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('mensagens')?.scrollIntoView({ behavior: 'smooth' }); }}>Mensagens</a>
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('treino')?.scrollIntoView({ behavior: 'smooth' }); }}>Treino da IA de vendas</a>
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('integracao')?.scrollIntoView({ behavior: 'smooth' }); }}>Integração com o Eng ERP</a>
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('agenda')?.scrollIntoView({ behavior: 'smooth' }); }}>Agenda e vendas</a>
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('campanhas')?.scrollIntoView({ behavior: 'smooth' }); }}>Campanhas e busca</a>
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('validacao')?.scrollIntoView({ behavior: 'smooth' }); }}>Validação de contatos</a>
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('ia')?.scrollIntoView({ behavior: 'smooth' }); }}>IA local</a>
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('receita')?.scrollIntoView({ behavior: 'smooth' }); }}>Base da Receita</a>
    <a class="link" href="#/config" onclick={(e) => { e.preventDefault(); document.getElementById('bases')?.scrollIntoView({ behavior: 'smooth' }); }}>Bases públicas</a>
  </nav>

  <QuadroLigado />

  <section class="card mb-4">
    <div class="card-titulo">Dados do escritório <span class="font-normal text-texto-3">aparecem no cabeçalho das propostas</span></div>
    {#if !esc}
      <Carregando />
    {:else}
      <form class="grade-form p-4" onsubmit={(e) => { e.preventDefault(); salvarEscritorio(); }}>
        <Campo rotulo="Razão social"><input class="input" bind:value={esc.razao_social} /></Campo>
        <Campo rotulo="Nome fantasia"><input class="input" bind:value={esc.nome_fantasia} /></Campo>
        <Campo rotulo="CNPJ" erro={erro === 'cnpj' ? 'CNPJ inválido' : undefined}>
          <div class="flex gap-2">
            <input class="input font-mono" value={esc.cnpj ?? ''} oninput={(e) => esc && (esc.cnpj = mascaraCnpj((e.target as HTMLInputElement).value))} />
            <button type="button" class="btn shrink-0" disabled={soCnpj(esc.cnpj).length !== 14 || buscandoCnpj} onclick={buscarCnpj}>{buscandoCnpj ? 'Buscando…' : 'Buscar na Receita'}</button>
          </div>
        </Campo>
        <Campo rotulo="Registro CREA"><input class="input" bind:value={esc.crea} placeholder="CREA-MG nº …" /></Campo>
        <Campo rotulo="Responsável técnico (assinatura)"><input class="input" bind:value={esc.responsavel} placeholder="Eng. Fulano de Tal" /></Campo>
        <Campo rotulo="Custo da sua hora" dica="Quanto custa uma hora sua (pró-labore + despesas fixas ÷ horas trabalhadas no mês). Usado na composição do preço das propostas.">
          <CampoValor bind:valor={esc.custo_hora} />
        </Campo>
        <Campo rotulo="Telefone"><input class="input" value={esc.telefone ?? ''} oninput={(e) => esc && (esc.telefone = mascaraTelefone((e.target as HTMLInputElement).value))} /></Campo>
        <Campo rotulo="E-mail" erro={erro === 'email' ? 'E-mail inválido' : undefined}><input class="input" bind:value={esc.email} /></Campo>
        <div class="grid grid-cols-[1fr_72px] gap-3">
          <Campo rotulo="Cidade"><input class="input" bind:value={esc.cidade} /></Campo>
          <Campo rotulo="UF"><input class="input uppercase" maxlength="2" bind:value={esc.uf} /></Campo>
        </div>
        <Campo rotulo="Endereço" classe="inteiro"><input class="input" bind:value={esc.endereco} /></Campo>
        <Campo rotulo="Dados bancários / PIX" classe="inteiro"><textarea class="input" rows="2" bind:value={esc.dados_bancarios}></textarea></Campo>
        <Campo rotulo="Texto padrão das propostas" dica="Aparece logo após o objeto, em toda proposta" classe="inteiro">
          <textarea class="input" rows="3" bind:value={esc.texto_padrao_proposta}></textarea>
        </Campo>
        <div class="inteiro flex justify-end"><button class="btn btn-primario">Salvar dados do escritório</button></div>
      </form>
    {/if}
  </section>

  <ConfigEmail />
  <ConfigMensagens />
  <ConfigTreino />
  <ConfigIntegracao />
  <ConfigComercial />
  <ConfigCampanhas />
  <ConfigValidacao />
  <ConfigIa />
  <ConfigReceita />
  <ConfigBasesPublicas />

  <section class="card mb-4">
    <div class="card-titulo">Banco de dados <span class="font-normal text-ok">● conectado{status.embutido ? ' · PostgreSQL do Eng (porta ' + status.conexao?.porta + ')' : ''}</span></div>
    {#if status.embutido}
      <p class="px-4 pt-3 text-[13px] text-texto-2">O Eng está usando o PostgreSQL que veio com ele: liga e desliga junto com o programa, com senha gerada automaticamente. Só altere abaixo se quiser trocar para outro PostgreSQL.</p>
    {/if}
    <form class="grade-form p-4" onsubmit={(e) => { e.preventDefault(); salvarConexao(); }}>
      <Campo rotulo="Servidor"><input class="input" bind:value={con.host} /></Campo>
      <Campo rotulo="Porta"><input class="input" type="number" bind:value={con.porta} /></Campo>
      <Campo rotulo="Usuário"><input class="input" bind:value={con.usuario} /></Campo>
      <Campo rotulo="Senha" dica="Em branco = mantém a atual"><input class="input" type="password" bind:value={con.senha} /></Campo>
      <Campo rotulo="Banco"><input class="input" bind:value={con.banco} /></Campo>
      <Campo rotulo="Pasta de arquivos"><input class="input" bind:value={pasta} /></Campo>
      <div class="inteiro flex items-center justify-between">
        <span class="text-[11px] text-texto-3">Arquivo de configuração: {status.arquivo_config}</span>
        <button class="btn">Testar e salvar conexão</button>
      </div>
    </form>
  </section>

  <ConfigSistema />
  <p class="mt-4 text-center text-[11px] text-texto-3">Eng v{status.versao} · tudo roda neste computador, sem nuvem.</p>
</div>
