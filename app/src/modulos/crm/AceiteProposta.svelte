<script lang="ts">
  // Aceite da proposta (2.22, ADR 0025): registra como o cliente fechou — canal, data, quem, referência,
  // valor fechado e o comprovante — e a venda fecha: proposta aceita, oportunidade ganha. O trabalho
  // é tocado fora do Eng.
  import { chamar, escolherArquivos, executar, tratarErro } from '$lib/api';
  import { hojeISO, moeda } from '$lib/formato';
  import { CANAIS_ACEITE } from './proposta';
  import type { PropostaCompleta } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import CampoValor from '$lib/ui/CampoValor.svelte';
  import Modal from '$lib/ui/Modal.svelte';

  let { aberto = $bindable(false), propostaId, onfeito }:
    { aberto?: boolean; propostaId: number | null; onfeito?: () => void } = $props();

  let pc = $state<PropostaCompleta | null>(null);
  let gravando = $state(false);
  let ac = $state({ canal: 'whatsapp', em: '', por: '', referencia: '', valor: null as string | null, obs: '', arquivo: '', opcao: 0 });

  async function iniciar(id: number) {
    pc = null;
    try {
      pc = await chamar('proposta_ver', { id });
    } catch (e) {
      tratarErro(e);
      aberto = false;
      return;
    }
    ac = { canal: 'whatsapp', em: hojeISO(), por: '', referencia: '', valor: pc.opcoes.length ? null : pc.proposta.total, obs: '', arquivo: '', opcao: 0 };
  }
  $effect(() => {
    if (aberto && propostaId) iniciar(propostaId);
  });

  const problema = $derived(
    pc?.opcoes.length && !ac.opcao ? 'Escolha a opção que o cliente fechou' : !(Number(ac.valor) > 0) ? 'Informe o valor fechado' : null,
  );
  const escolhida = $derived(pc?.opcoes.find((o) => o.numero === ac.opcao));
  function escolher(n: number) {
    ac.opcao = n;
    ac.valor = pc?.opcoes.find((o) => o.numero === n)?.total ?? ac.valor;
  }

  async function escolherComprovante() {
    const l = await escolherArquivos();
    if (l.length) ac.arquivo = l[0];
  }

  async function registrar() {
    if (!propostaId || problema) return;
    gravando = true;
    const r = await executar('proposta_aceitar', {
      id: propostaId,
      dados: {
        canal: ac.canal || null, em: ac.em || null, por: ac.por || null, referencia: ac.referencia || null,
        valor: ac.valor, obs: ac.obs || null, arquivo: ac.arquivo || null, opcao: ac.opcao || null,
      },
    }, 'Proposta aceita — venda fechada');
    gravando = false;
    if (r) {
      aberto = false;
      onfeito?.();
    }
  }
</script>

<Modal bind:aberto titulo="Proposta aceita" largura="max-w-2xl" onenviar={registrar}>
  {#if !pc}
    <p class="text-[13px] text-texto-3">Carregando…</p>
  {:else}
    {@const p = pc.proposta}
    <p class="mb-3 text-[13px] text-texto-2">{p.codigo} Rev.{p.revisao} · {p.empresa_nome} · proposta de {moeda(p.total)}. Registre como o cliente fechou: a oportunidade fica ganha pelo valor fechado.</p>
    {#if pc.opcoes.length}
      <div class="mb-3">
        <div class="rotulo">Qual opção o cliente fechou</div>
        <div class="flex flex-col gap-1">
          {#each pc.opcoes as o (o.numero)}
            <label class="flex items-center gap-2 rounded-[2px] border border-borda px-3 py-2 text-[13px] {ac.opcao === o.numero ? 'border-acento bg-acento-suave' : ''}">
              <input type="radio" name="opcao-aceite" checked={ac.opcao === o.numero} onchange={() => escolher(o.numero)} />
              <span class="flex-1"><b>{o.numero}. {o.nome}</b>{o.recomendada ? ' (recomendada)' : ''}{#if o.descricao}<span class="text-texto-3"> — {o.descricao}</span>{/if}</span>
              <span class="font-mono">{moeda(o.total)}</span>
            </label>
          {/each}
        </div>
      </div>
    {/if}
    <div class="grade-form">
      <Campo rotulo="Como aceitou">
        <select class="input" bind:value={ac.canal}>{#each Object.entries(CANAIS_ACEITE) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
      </Campo>
      <Campo rotulo="Quando"><input class="input" type="date" bind:value={ac.em} /></Campo>
      <Campo rotulo="Quem aceitou"><input class="input" bind:value={ac.por} placeholder="Nome e cargo" /></Campo>
      <Campo rotulo="Nº do pedido/contrato"><input class="input" bind:value={ac.referencia} placeholder="se houver" /></Campo>
      <Campo rotulo="Valor fechado" dica={escolhida ? (Number(ac.valor) !== Number(escolhida.total) ? `Opção: ${moeda(escolhida.total)}` : 'Mude se fechou por outro valor na conversa') : Number(ac.valor) !== Number(p.total) ? `Proposta: ${moeda(p.total)}` : 'Mude se fechou por outro valor na conversa'}><CampoValor bind:valor={ac.valor} /></Campo>
      <Campo rotulo="Comprovante (opcional)">
        <div class="flex gap-1"><input class="input" readonly value={ac.arquivo ? ac.arquivo.split(/[\\/]/).pop() : ''} placeholder="print do WhatsApp, PDF…" /><button class="btn btn-sm" type="button" onclick={escolherComprovante}>…</button></div>
      </Campo>
      <Campo rotulo="Observação" classe="inteiro"><textarea class="input" rows="2" bind:value={ac.obs}></textarea></Campo>
    </div>
    {#if problema}<p class="mt-3 text-[12px] text-alerta">{problema}</p>{/if}
  {/if}
  {#snippet rodape()}
    <button class="btn" onclick={() => (aberto = false)}>Cancelar</button>
    <button class="btn btn-ok" disabled={!!problema || gravando || !pc} onclick={registrar}>{gravando ? 'Registrando…' : 'Registrar aceite'}</button>
  {/snippet}
</Modal>
