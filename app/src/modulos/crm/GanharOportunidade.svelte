<script lang="ts">
  // "Ganha" no funil ou na oportunidade: com proposta enviada, registra o aceite (2.22, ADR 0025: o aceite
  // fecha a venda). Sem proposta enviada, oferece enviar o rascunho, criar a proposta ou só marcar ganha.
  import { chamar, executar, tratarErro } from '$lib/api';
  import { ir } from '$lib/rota.svelte';
  import { moeda } from '$lib/formato';
  import type { Proposta } from '$lib/tipos';
  import Modal from '$lib/ui/Modal.svelte';
  import AceiteProposta from './AceiteProposta.svelte';

  let { oportunidadeId = $bindable(null), onmudou }: { oportunidadeId?: number | null; onmudou?: () => void } = $props();

  let escolha = $state(false);
  let assistente = $state(false);
  let propostaId = $state<number | null>(null);
  let rascunho = $state<Proposta | null>(null);
  let opId = $state<number | null>(null);

  $effect(() => {
    if (oportunidadeId != null) {
      const id = oportunidadeId;
      oportunidadeId = null;
      decidir(id);
    }
  });

  async function decidir(id: number) {
    opId = id;
    try {
      const ps = await chamar('proposta_listar', { filtro: { oportunidade_id: id } });
      const maior = (l: Proposta[]) => l.sort((a, b) => b.revisao - a.revisao)[0] ?? null;
      const enviada = maior(ps.filter((p) => p.status === 'enviada'));
      if (enviada) {
        propostaId = enviada.id;
        assistente = true;
        return;
      }
      rascunho = maior(ps.filter((p) => p.status === 'rascunho'));
      escolha = true;
    } catch (e) {
      tratarErro(e);
    }
  }
  async function enviarESeguir() {
    if (!rascunho) return;
    if (await executar('proposta_enviar', { id: rascunho.id }, 'Proposta marcada como enviada')) {
      escolha = false;
      propostaId = rascunho.id;
      assistente = true;
    }
  }
  async function criarProposta() {
    if (opId == null) return;
    const r = await executar('proposta_criar', { oportunidade_id: opId }, 'Proposta criada');
    if (r) { escolha = false; ir(`/propostas/${r.proposta.id}`); }
  }
  async function soGanha() {
    if (opId == null) return;
    if (await executar('oportunidade_mover', { id: opId, estagio: 'ganha' }, 'Oportunidade marcada como ganha')) {
      escolha = false;
      onmudou?.();
    }
  }
</script>

<Modal bind:aberto={escolha} titulo="Oportunidade ganha" largura="max-w-md">
  {#if rascunho}
    <p class="text-[13px] text-texto-2">A proposta {rascunho.codigo} Rev.{rascunho.revisao} ({moeda(rascunho.total)}) ainda está em rascunho. O que formaliza a contratação é a proposta: marque como enviada e registre o aceite.</p>
  {:else}
    <p class="text-[13px] text-texto-2">Esta oportunidade ainda não tem proposta. A venda se fecha pela proposta aceita: crie a proposta (pode ser rápida, com o valor combinado) e depois registre o aceite.</p>
  {/if}
  {#snippet rodape()}
    <button class="btn" onclick={soGanha} title="Só muda o estágio no funil">Só marcar ganha</button>
    {#if rascunho}
      <button class="btn btn-primario" onclick={enviarESeguir}>Enviada → registrar aceite</button>
    {:else}
      <button class="btn btn-primario" onclick={criarProposta}>Criar proposta</button>
    {/if}
  {/snippet}
</Modal>

<AceiteProposta bind:aberto={assistente} {propostaId} onfeito={() => onmudou?.()} />
