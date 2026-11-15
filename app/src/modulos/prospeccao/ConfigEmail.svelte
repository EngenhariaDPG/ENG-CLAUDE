<script lang="ts">
  import { onMount } from 'svelte';
  import { abrirLink, chamar, executar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { ConfigEmail, EmailPublico, Preferencias } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  let cfg = $state<EmailPublico | null>(null);
  let testando = $state(false);
  let avancado = $state(false);

  onMount(async () => {
    try {
      cfg = (await chamar('sistema_preferencias')).email;
    } catch (e) {
      tratarErro(e);
    }
  });

  function numeros(c: EmailPublico): ConfigEmail {
    return {
      ...c,
      nome_remetente: c.nome_remetente || null,
      smtp_porta: Number(c.smtp_porta), imap_porta: Number(c.imap_porta),
      limite_inicial: Number(c.limite_inicial), limite_maximo: Number(c.limite_maximo), aumento_semanal: Number(c.aumento_semanal),
      hora_inicio: Number(c.hora_inicio), hora_fim: Number(c.hora_fim), intervalo_min_s: Number(c.intervalo_min_s),
    };
  }
  async function salvar() {
    if (!cfg) return;
    const r = await executar('sistema_preferencias_salvar', { email: numeros(cfg) }, 'E-mail salvo');
    if (r) cfg = r.email;
  }
  async function testar() {
    if (!cfg) return;
    testando = true;
    try {
      const r = await chamar('email_testar', { email: numeros(cfg) });
      toast.ok(r.mensagem);
    } catch (e) {
      tratarErro(e);
    } finally {
      testando = false;
    }
  }
</script>

<section class="card mb-4" id="email">
  <div class="card-titulo">E-mail (Gmail) <span class="font-normal text-texto-3">envio no ritmo seguro e leitura das respostas</span></div>
  {#if !cfg}
    <Carregando />
  {:else}
    <form class="space-y-4 p-4" onsubmit={(e) => { e.preventDefault(); salvar(); }}>
      <ol class="list-decimal space-y-0.5 pl-5 text-[12px] text-texto-2">
        <li>Na sua Conta Google, ative a <b>verificação em duas etapas</b>.</li>
        <li>Crie uma <b>senha de app</b> (16 letras) — <button type="button" class="link" onclick={() => abrirLink('https://myaccount.google.com/apppasswords')}>abrir a página do Google</button>.</li>
        <li>Cole abaixo, clique em <b>Testar</b> e ligue o envio. A senha fica só neste computador.</li>
      </ol>
      <div class="grade-form">
        <Campo rotulo="Seu Gmail"><input class="input" type="email" bind:value={cfg.endereco} placeholder="voce@gmail.com" /></Campo>
        <Campo rotulo="Senha de app" dica={cfg.tem_senha ? 'Já salva; em branco mantém a atual' : '16 letras, sem a senha normal da conta'}>
          <input class="input font-mono" type="password" bind:value={cfg.senha_app} placeholder={cfg.tem_senha ? '••••••••••••••••' : 'abcd efgh ijkl mnop'} />
        </Campo>
        <Campo rotulo="Nome que aparece" dica="Vazio = responsável técnico do escritório"><input class="input" bind:value={cfg.nome_remetente} /></Campo>
        <div class="space-y-1.5 self-end pb-1 text-[13px]">
          <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.ativo} /> Envio ligado</label>
          <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.ler_respostas} /> Ler respostas (a cada 5 min)</label>
          <label class="flex items-center gap-2"><input type="checkbox" bind:checked={cfg.rodape_sair} /> "Responda SAIR" no primeiro contato</label>
        </div>
      </div>
      <div>
        <div class="rotulo">Ritmo (proteção da sua conta)</div>
        <div class="flex flex-wrap items-center gap-2 text-[13px]">
          Começar com <input class="input w-16" type="number" min="1" bind:value={cfg.limite_inicial} /> primeiros contatos por dia,
          subir <input class="input w-16" type="number" min="0" bind:value={cfg.aumento_semanal} /> por semana até
          <input class="input w-16" type="number" min="1" max="200" bind:value={cfg.limite_maximo} />.
          Dias úteis das <input class="input w-14" type="number" min="0" max="23" bind:value={cfg.hora_inicio} />h às
          <input class="input w-14" type="number" min="1" max="24" bind:value={cfg.hora_fim} />h, um e-mail a cada
          <input class="input w-20" type="number" min="0" bind:value={cfg.intervalo_min_s} /> s no mínimo.
        </div>
        <p class="mt-1 text-[11px] text-texto-3">Respostas, follow-ups e mensagens de tarefas não contam no limite de primeiros contatos. O Gmail gratuito aceita até ~500 destinatários por dia; para prospecção, poucos e bons protege a sua reputação.</p>
      </div>
      <div>
        <div class="rotulo">Formulário do site</div>
        <div class="grade-form">
          <Campo rotulo="Remetente(s) do formulário" dica="Quem manda o e-mail do formulário (ex.: wordpress@seusite.com.br); separe por vírgula">
            <input class="input" value={cfg.formulario_remetentes.join(', ')} oninput={(e) => cfg && (cfg.formulario_remetentes = (e.currentTarget as HTMLInputElement).value.split(/[,;\s]+/).filter(Boolean))} />
          </Campo>
          <Campo rotulo="Trecho do assunto" dica="Opcional: só os e-mails com isto no assunto (ex.: Novo contato)"><input class="input" bind:value={cfg.formulario_assunto} /></Campo>
        </div>
        <p class="mt-1 text-[11px] text-texto-3">Com "Ler respostas" ligado, cada e-mail do formulário vira um contato em <a class="link" href="#/entradas">Entradas</a>, com a tarefa de responder em até 2 horas. O Eng lê nome, e-mail, telefone, empresa, cidade e mensagem pelos rótulos do e-mail.</p>
      </div>
      <button type="button" class="link text-[12px]" onclick={() => (avancado = !avancado)}>{avancado ? 'Esconder' : 'Mostrar'} servidores</button>
      {#if avancado}
        <div class="grade-form">
          <Campo rotulo="SMTP (envio)"><div class="flex gap-1"><input class="input" bind:value={cfg.smtp_host} /><input class="input w-20" type="number" bind:value={cfg.smtp_porta} /></div></Campo>
          <Campo rotulo="IMAP (leitura)"><div class="flex gap-1"><input class="input" bind:value={cfg.imap_host} /><input class="input w-20" type="number" bind:value={cfg.imap_porta} /></div></Campo>
          <Campo rotulo="Segurança">
            <select class="input" bind:value={cfg.seguranca}><option value="tls">TLS (Gmail)</option><option value="starttls">STARTTLS</option><option value="nenhuma">Nenhuma (só teste local)</option></select>
          </Campo>
        </div>
      {/if}
      <div class="flex justify-end gap-2">
        <button type="button" class="btn" disabled={testando} onclick={testar}>{testando ? 'Testando…' : 'Testar envio e leitura'}</button>
        <button class="btn btn-primario">Salvar</button>
      </div>
    </form>
  {/if}
</section>
