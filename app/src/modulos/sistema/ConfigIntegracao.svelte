<script lang="ts">
  // Integração com o Eng ERP (ADR 0039): a porta por onde o ERP conversa com o Comercial, a chave,
  // os endereços para configurar no ERP, o que falta o ERP buscar e os avisos que ele mandou.
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '$lib/api';
  import { dataHora } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import type { AvisoRecebido, IntegracaoTela } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  const TIPOS: Record<string, string> = { contrato: 'Contrato', os: 'Ordem de serviço', fatura: 'Fatura' };
  let t = $state<IntegracaoTela | null>(null);
  let d = $state({ ativo: false, porta: 8794, na_rede: false });
  let verChave = $state(false);
  let salvando = $state(false);

  async function carregar() {
    try {
      t = await chamar('integracao_ver', {});
      if (t) d = { ativo: t.config.ativo, porta: t.config.porta, na_rede: t.config.na_rede };
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  async function salvar() {
    salvando = true;
    const r = await executar('integracao_salvar', { ativo: d.ativo, porta: Number(d.porta), na_rede: d.na_rede }, d.ativo ? 'Integração ligada' : 'Integração desligada');
    if (r) {
      t = r;
      // o servidor abre a porta em até 3 s
      setTimeout(carregar, 3500);
    }
    salvando = false;
  }
  async function novaChave() {
    const r = await executar('integracao_nova_chave', {}, 'Chave nova gerada: troque no Eng ERP');
    if (r) t = r;
  }
  async function refazer(a: AvisoRecebido) {
    if (await executar('integracao_refazer', { id: a.id }, 'Aviso aplicado')) carregar();
  }
  function copiar(s: string) {
    navigator.clipboard?.writeText(s);
    toast.ok('Copiado');
  }
  const mudou = $derived(!!t && (d.ativo !== t.config.ativo || Number(d.porta) !== t.config.porta || d.na_rede !== t.config.na_rede));
</script>

<section class="card" id="integracao">
  <div class="card-titulo"><span>Integração com o Eng ERP</span></div>
  <div class="space-y-4 p-4 text-[13px]">
    {#if !t}
      <Carregando />
    {:else}
      <p class="text-[12px] text-texto-3">
        O Eng ERP (contratos, orçamentos, ordens de serviço, contas a pagar e a receber) é um programa à parte. Ligue a porta e copie o endereço e a chave nas configurações do ERP:
        ele busca os clientes, os serviços e as vendas fechadas daqui, e manda de volta os contratos, as OS concluídas e as faturas — que entram na carteira, na história do cliente e na agenda.
      </p>
      <div class="grid gap-3 sm:grid-cols-3">
        <label class="flex items-center gap-2 pt-5"><input type="checkbox" bind:checked={d.ativo} /> Abrir a porta para o Eng ERP</label>
        <Campo rotulo="Porta" dica="de 1024 a 65535"><input class="input" type="number" min="1024" max="65535" bind:value={d.porta} /></Campo>
        <label class="flex items-center gap-2 pt-5" title="Sem isto, só um ERP instalado neste mesmo computador conversa"><input type="checkbox" bind:checked={d.na_rede} /> Aceitar o ERP de outro computador da rede</label>
      </div>
      {#if mudou}
        <div class="flex justify-end"><button class="btn btn-primario btn-sm" disabled={salvando} onclick={salvar}>Salvar</button></div>
      {/if}
      {#if d.na_rede && d.ativo}
        <p class="text-[12px] text-alerta">Na rede, o Windows pode perguntar se libera o Eng no firewall: libere só para "redes privadas".</p>
      {/if}

      {#if t.config.ativo}
        <div class="space-y-2 rounded-[2px] border border-borda p-3">
          <div class="flex items-center gap-2">
            <span class="inline-block h-2 w-2 rounded-full {t.porta.ouvindo ? 'bg-ok' : 'bg-alerta'}"></span>
            {#if t.porta.ouvindo}Porta aberta ({t.porta.ouvindo}){:else if t.porta.erro}<span class="text-alerta">{t.porta.erro}</span>{:else}Abrindo a porta…{/if}
            <button class="link ml-auto text-[12px]" onclick={carregar}>atualizar</button>
          </div>
          <div class="grid grid-cols-[110px_1fr] items-center gap-x-2 gap-y-1">
            <span class="text-texto-3">Endereço</span>
            <span class="flex flex-wrap gap-2">
              {#each t.enderecos as e (e)}<button class="rounded-[2px] bg-superficie-2 px-2 py-0.5 font-mono text-[12px]" title="Copiar" onclick={() => copiar(e)}>{e}</button>{/each}
            </span>
            <span class="text-texto-3">Chave</span>
            <span class="flex items-center gap-2">
              <code class="rounded-[2px] bg-superficie-2 px-2 py-0.5 text-[12px]">{verChave ? t.config.chave : '•'.repeat(16)}</code>
              <button class="link text-[12px]" onclick={() => (verChave = !verChave)}>{verChave ? 'esconder' : 'mostrar'}</button>
              <button class="link text-[12px]" onclick={() => t && copiar(t.config.chave)}>copiar</button>
              <button class="btn btn-sm btn-fantasma ml-auto" onclick={novaChave}>Gerar chave nova</button>
            </span>
          </div>
        </div>
      {/if}

      {#if t.situacao}
        {@const s = t.situacao}
        <div class="grid gap-3 sm:grid-cols-3">
          <div class="rounded-[2px] bg-superficie-2 px-3 py-2"><div class="rotulo">Último contato do ERP</div>{s.ultimo_contato ? dataHora(s.ultimo_contato) : 'nunca'}</div>
          <div class="rounded-[2px] bg-superficie-2 px-3 py-2"><div class="rotulo">Mudanças esperando o ERP</div>{s.pendentes}</div>
          <div class="rounded-[2px] bg-superficie-2 px-3 py-2"><div class="rotulo">Avisos do ERP com erro</div><span class={s.avisos_com_erro ? 'text-alerta' : ''}>{s.avisos_com_erro}</span></div>
        </div>
        {#if s.avisos.length}
          <div class="overflow-x-auto">
            <table class="tabela">
              <thead><tr><th>Recebido</th><th>Aviso</th><th>Cliente</th><th>O que o Comercial fez</th><th></th></tr></thead>
              <tbody>
                {#each s.avisos as a (a.id)}
                  <tr>
                    <td class="text-[12px] whitespace-nowrap">{dataHora(a.recebido_em)}</td>
                    <td class="text-[12px]">{TIPOS[a.tipo] ?? a.tipo}</td>
                    <td class="text-[12px]">{#if a.empresa_id}<a class="link" href={`#/empresas/${a.empresa_id}`}>{a.empresa_nome}</a>{:else}—{/if}</td>
                    <td class="text-[12px] {a.erro ? 'text-alerta' : 'text-texto-2'}">{a.erro ?? a.resultado ?? ''}</td>
                    <td class="text-right">{#if a.erro}<button class="btn btn-sm" title="Depois de cadastrar o cliente, por exemplo" onclick={() => refazer(a)}>Refazer</button>{/if}</td>
                  </tr>
                {/each}
              </tbody>
            </table>
          </div>
        {/if}
      {/if}
    {/if}
  </div>
</section>
