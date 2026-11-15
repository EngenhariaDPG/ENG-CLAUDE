<script lang="ts">
  // A cobrança dos atrasados: os clientes com títulos vencidos, quem precisa de contato hoje primeiro,
  // com a mensagem pronta. O WhatsApp e o e-mail abrem pelo link (sem automação); depois de cobrar,
  // registra-se o contato e o próximo combinado — é essa data que traz o cliente de volta à lista de
  // hoje (a "tarefa" de cobrar).
  import { onMount } from 'svelte';
  import type { Devedor } from '../gerado/api';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { data as dataBr, hojeISO, moeda, somarDias } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import { linkEmail, linkWhatsapp } from '../comum';
  import { abrirLink, chamar, contexto, tratar } from '../contexto';

  let lista = $state<Devedor[] | null>(null);
  let contato = $state<{ d: Devedor; canal: string; obs: string; proximo: string } | null>(null);

  onMount(async () => {
    try {
      lista = await chamar('fin_cobranca');
    } catch (e) {
      contexto().tratarErro(e);
    }
  });
  function cobrar(d: Devedor, canal: 'whatsapp' | 'email') {
    const url = canal === 'whatsapp' ? linkWhatsapp(d.mensagem) : linkEmail(`Pagamento em aberto — ${d.pessoa}`, d.mensagem);
    void abrirLink(url);
    contato = { d, canal, obs: '', proximo: somarDias(hojeISO(), 3) };
  }
  async function copiar(d: Devedor) {
    try {
      await navigator.clipboard.writeText(d.mensagem);
      contexto().ok('Mensagem copiada');
    } catch (e) {
      contexto().tratarErro(e);
    }
  }
  const form = new Formulario(async () => {
    if (!contato) return;
    lista = await chamar('fin_cobranca_registrar', {
      contato: { titulos: contato.d.titulos.map((t) => t.id), canal: contato.canal, obs: contato.obs || null, proximo_contato: contato.proximo || null },
    });
    contexto().ok('Contato registrado');
    contato = null;
  }, tratar);
  const total = $derived((lista ?? []).reduce((s, d) => s + Number(d.total), 0));
</script>

{#if !lista}
  <Carregando />
{:else if lista.length === 0}
  <div class="card px-4 py-6 text-center text-[13px] text-texto-2">Nenhum título a receber atrasado.</div>
{:else}
  <p class="text-[13px] text-texto-2">{lista.length} cliente(s) com {moeda(total)} em atraso.</p>
  {#each lista as d (d.pessoa + (d.documento ?? ''))}
    <section class="card">
      <div class="flex flex-wrap items-center gap-2 px-4 pt-3">
        <b class="text-[14px]">{d.pessoa}</b>
        {#if d.cobrar_hoje}<Badge texto="cobrar hoje" tom="amarelo" />{:else if d.proximo_contato}<span class="text-[12px] text-texto-3">próximo contato {dataBr(d.proximo_contato)}</span>{/if}
        <span class="ml-auto num font-semibold">{moeda(d.total)}</span>
        <span class="text-[12px] text-perigo">{d.dias} dia(s) de atraso</span>
      </div>
      <table class="tabela">
        <tbody>
          {#each d.titulos as t (t.id)}
            <tr>
              <td class="text-[12px]">{t.codigo}</td>
              <td class="text-[12px]">{t.descricao}{t.documento_fiscal ? ` · NF ${t.documento_fiscal}` : ''}</td>
              <td class="text-[12px] whitespace-nowrap">venceu {dataBr(t.vencimento)}</td>
              <td class="num text-right">{moeda(t.saldo)}</td>
              <td class="text-[11px] text-texto-3">{t.ultimo_em ? `cobrado por ${t.ultimo_canal} em ${dataBr(t.ultimo_em.slice(0, 10))}${t.ultimo_obs ? `: ${t.ultimo_obs}` : ''}` : 'nunca cobrado'}</td>
            </tr>
          {/each}
        </tbody>
      </table>
      <div class="flex flex-wrap justify-end gap-2 px-4 pb-3">
        <button class="btn btn-fantasma btn-sm" onclick={() => copiar(d)}>Copiar mensagem</button>
        <button class="btn btn-sm" onclick={() => cobrar(d, 'email')}>E-mail</button>
        <button class="btn btn-ok btn-sm" onclick={() => cobrar(d, 'whatsapp')}>WhatsApp</button>
        <button class="btn btn-sm" onclick={() => (contato = { d, canal: 'telefone', obs: '', proximo: somarDias(hojeISO(), 3) })}>Registrar contato</button>
      </div>
    </section>
  {/each}
{/if}

{#if contato}
  <FormModal bind:aberto={() => contato !== null, (v) => { if (!v) contato = null; }} titulo={`Cobrança de ${contato.d.pessoa}`} {form} largura="max-w-lg" rotulo="Registrar">
    <Campo rotulo="Por onde">
      <select class="input" bind:value={contato.canal}>
        <option value="whatsapp">WhatsApp</option><option value="email">E-mail</option><option value="telefone">Telefone</option><option value="outro">Outro</option>
      </select>
    </Campo>
    <Campo rotulo="Cobrar de novo em" erro={form.de('proximo_contato', 'De hoje em diante')}><input class="input" type="date" bind:value={contato.proximo} /></Campo>
    <Campo rotulo="O que ficou combinado" classe="inteiro"><input class="input" bind:value={contato.obs} placeholder="Ex.: paga na sexta" /></Campo>
  </FormModal>
{/if}
