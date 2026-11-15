<script lang="ts">
  import Campo from '$lib/ui/Campo.svelte';
  import { chamar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { StatusSistema } from '$lib/tipos';

  let { status, onconectado }: { status: StatusSistema; onconectado: () => void } = $props();

  let c = $state({
    host: status.conexao?.host ?? '127.0.0.1',
    porta: status.conexao?.porta ?? 5432,
    usuario: status.conexao?.usuario ?? 'postgres',
    senha: '',
    banco: status.conexao?.banco ?? 'eng',
  });
  let pasta = $state('');
  let conectando = $state(false);
  let manual = $state(!status.embutido_disponivel);
  let tentando = $state(false);

  async function tentarDeNovo() {
    tentando = true;
    try {
      await chamar('sistema_iniciar');
      onconectado();
    } catch (e) {
      tratarErro(e);
    } finally {
      tentando = false;
    }
  }

  async function conectar() {
    conectando = true;
    try {
      await chamar('sistema_configurar', { conexao: { ...c, porta: Number(c.porta) }, pasta_arquivos: pasta || null });
      toast.ok('Conectado. Banco pronto para uso.');
      onconectado();
    } catch (e) {
      tratarErro(e);
    } finally {
      conectando = false;
    }
  }
</script>

<div class="flex min-h-full items-center justify-center p-6">
  {#if !manual}
  <div class="card w-full max-w-lg p-6">
    <div class="mb-3 flex items-center gap-2"><img src="/icone.svg" alt="" class="h-8 w-8" /><span class="text-lg font-semibold">Eng CRM</span></div>
    <h1 class="text-base font-semibold">Não consegui ligar o banco de dados</h1>
    {#if status.erro}
      <p class="mt-3 rounded-[2px] border border-perigo/30 bg-perigo-suave px-3 py-2 text-[13px] leading-relaxed text-perigo">{status.erro}</p>
    {/if}
    <p class="mt-3 text-[13px] text-texto-2">O Eng traz o próprio banco de dados (PostgreSQL) e liga ele sozinho. Se o problema foi resolvido, tente de novo. Se preferir, use um PostgreSQL já instalado neste computador.</p>
    <div class="mt-5 flex justify-between gap-2">
      <button class="btn btn-fantasma" onclick={() => (manual = true)}>Usar outro PostgreSQL…</button>
      <button class="btn btn-primario" disabled={tentando} onclick={tentarDeNovo}>{tentando ? 'Ligando…' : 'Tentar de novo'}</button>
    </div>
  </div>
  {:else}
  <div class="card w-full max-w-lg">
    <div class="border-b border-borda px-6 py-5">
      <div class="mb-3 flex items-center gap-2"><img src="/icone.svg" alt="" class="h-8 w-8" /><span class="text-lg font-semibold">Eng CRM</span></div>
      <h1 class="text-base font-semibold">Conectar ao PostgreSQL</h1>
      <p class="mt-1 text-[13px] text-texto-2">
        O Eng guarda tudo num PostgreSQL (versão 14 ou mais nova). Informe a conexão; o banco é criado e preparado automaticamente.
      </p>
      {#if status.erro}
        <p class="mt-3 rounded-[2px] border border-perigo/30 bg-perigo-suave px-3 py-2 text-xs text-perigo">Última tentativa: {status.erro}</p>
      {/if}
    </div>
    <form class="grade-form px-6 py-5" onsubmit={(e) => { e.preventDefault(); conectar(); }}>
      <Campo rotulo="Servidor"><input class="input" bind:value={c.host} /></Campo>
      <Campo rotulo="Porta"><input class="input" type="number" bind:value={c.porta} /></Campo>
      <Campo rotulo="Usuário"><input class="input" bind:value={c.usuario} /></Campo>
      <Campo rotulo="Senha"><input class="input" type="password" bind:value={c.senha} autofocus /></Campo>
      <Campo rotulo="Nome do banco" dica="Letras, números e _"><input class="input" bind:value={c.banco} /></Campo>
      <Campo rotulo="Pasta de arquivos (opcional)" dica="Backups e anexos. Padrão: Documentos\Eng"><input class="input" bind:value={pasta} /></Campo>
      <div class="inteiro flex items-center justify-between pt-1">
        <span class="text-[11px] text-texto-3">Config: {status.arquivo_config}</span>
        <span class="flex gap-2">
          {#if status.embutido_disponivel}<button type="button" class="btn btn-fantasma" onclick={() => (manual = false)}>Voltar</button>{/if}
          <button class="btn btn-primario" disabled={conectando}>{conectando ? 'Conectando…' : 'Conectar e preparar banco'}</button>
        </span>
      </div>
    </form>
  </div>
  {/if}
</div>
