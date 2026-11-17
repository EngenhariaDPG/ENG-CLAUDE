<script lang="ts">
  // A conexão com o banco de dados (PostgreSQL). Saiu de Configuracoes.svelte na 2.42 (ADR 0049).
  import { untrack } from 'svelte';
  import { executar } from '$lib/api';
  import type { StatusSistema } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';

  let { status, onalterado }: { status: StatusSistema; onalterado: () => void } = $props();

  // valores de partida: a conexão em uso (a senha nunca volta do servidor; em branco = mantém)
  // (`untrack`: só o valor de partida; o formulário não acompanha o status que chega depois)
  let con = $state(untrack(() => ({
    host: status.conexao?.host ?? '127.0.0.1', porta: status.conexao?.porta ?? 5432,
    usuario: status.conexao?.usuario ?? 'postgres', senha: '', banco: status.conexao?.banco ?? 'eng',
  })));
  let pasta = $state(untrack(() => status.pasta_arquivos));

  async function salvar() {
    if (await executar('sistema_configurar', { conexao: { ...con, porta: Number(con.porta) }, pasta_arquivos: pasta }, 'Conexão atualizada')) onalterado();
  }
</script>

<section class="card mb-4" id="banco">
  <div class="card-titulo">Banco de dados <span class="font-normal text-ok">● conectado{status.embutido ? ' · PostgreSQL do Eng (porta ' + status.conexao?.porta + ')' : ''}</span></div>
  {#if status.embutido}
    <p class="px-4 pt-3 text-[13px] text-texto-2">O Eng está usando o PostgreSQL que veio com ele: liga e desliga junto com o programa, com senha gerada automaticamente. Só altere abaixo se quiser trocar para outro PostgreSQL.</p>
  {/if}
  <form class="grade-form p-4" onsubmit={(e) => { e.preventDefault(); salvar(); }}>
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
