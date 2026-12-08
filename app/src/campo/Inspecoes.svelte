<script lang="ts">
  // As inspeções no celular (fase 15, F15-R05): as feitas aqui e as últimas do ERP, da mais nova para a mais antiga,
  // com a busca pelo equipamento, o número e a obra. Toque abre a inspeção (as respostas, o PDF e "Corrigir").
  import { data as dataBr } from '$lib/formato';
  import { CLASSE_ETIQUETA } from '$lib/situacao';
  import Busca from './Busca.svelte';
  import { listarInspecoes, naoConformes, ROTULO_SITUACAO } from './inspecoes';
  import { campo, visao } from './nucleo.svelte';
  import { ir } from './navegacao.svelte';
  import { achou } from './texto';
  import { resolvedor } from './visao';

  const v = $derived(visao());
  const id = $derived(resolvedor(campo.dados));
  const equip = (eid: number) => v.equipamentos.find((e) => e.resumo.id === id(eid));
  let busca = $state('');
  const lista = $derived(
    listarInspecoes(campo.dados, campo.fila, campo.mudancas)
      .filter((i) => achou(busca, equip(i.equipamento_id)?.resumo.identificacao, i.codigo, equip(i.equipamento_id)?.obra?.nome)),
  );
  /** a cor da situação: a enviar e a correção que espera em amarelo; a do ERP sem cor */
  const cor = (s: string) => (s === 'no-erp' ? CLASSE_ETIQUETA.cinza : s === 'esperando' ? CLASSE_ETIQUETA.azul : CLASSE_ETIQUETA.amarelo);
</script>

<section class="space-y-2" data-inspecoes>
  <Busca bind:valor={busca} dica="Buscar pelo equipamento, número ou obra" />
  {#each lista as i (i.uuid)}
    {@const e = equip(i.equipamento_id)}
    {@const nc = naoConformes(i.nova)}
    <button class="t-cartao block w-full space-y-1 text-left" onclick={() => ir({ nome: 'inspecao', uuid: i.uuid })} data-inspecao-item={i.uuid}>
      <span class="flex items-center justify-between gap-2">
        <span class="font-medium">{e?.resumo.identificacao ?? 'equipamento'}</span>
        <span class="rounded-[2px] border px-1.5 t-legenda {cor(i.situacao)}" data-situacao={i.situacao}>{ROTULO_SITUACAO[i.situacao]}</span>
      </span>
      <span class="block t-legenda text-texto-2">{dataBr(i.data)}{i.codigo ? ` · ${i.codigo}` : ''}{e?.obra ? ` · ${e.obra.nome}` : ''}</span>
      <span class="block t-legenda {nc ? 'text-perigo' : 'text-texto-3'}">{i.nova.itens.length} perguntas · {nc} não conforme(s)</span>
    </button>
  {/each}
  {#if !lista.length}<p class="t-legenda text-texto-3">{busca ? `Nada com "${busca}".` : 'Nenhuma inspeção ainda. Comece pela ficha do equipamento.'}</p>{/if}
</section>
