<script lang="ts">
  // A ficha do equipamento (fase 8 do acabamento): no molde de ficha, com as abas
  //   Resumo     — a obra atual, a liberação, a próxima inspeção e as pendências abertas (F8-R02, F8-R05);
  //   Dados      — a ficha com os campos próprios do tipo (F8-R01, F8-R09);
  //   Inspeções  — a lista, com as fotos e o relatório em PDF de cada uma (F8-R08) e o laudo (F12-R04);
  //   Checklist  — os itens da próxima inspeção; dá para guardar como modelo do tipo (F8-R04, F8-R09).
  // "Fazer a inspeção" abre a tela da inspeção (a mesma do Eng Campo, no celular).
  import { chamar, executar, tratarErro } from '../api';
  import type { EquipamentoCompleto, Laudo } from '../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import CabecalhoFicha from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import DocumentosDe from '../ui/DocumentosDe.svelte';
  import FichaDados from './equipamentos/FichaDados.svelte';
  import ObraAtual from './equipamentos/ObraAtual.svelte';
  import VerInspecao from './equipamentos/VerInspecao.svelte';
  import { CONCLUSAO, RESPOSTA, SITUACAO } from './equipamentos/comum';

  let { id }: { id?: number } = $props();
  let e = $state<EquipamentoCompleto | null>(null);
  let aba = $state('resumo');
  let vendo = $state<number | null>(null);

  // F12-R04: os laudos do equipamento (o da inspeção na lista; o último no alto da ficha)
  let laudos = $state<Laudo[]>([]);
  const carregar = () => {
    if (!id) return;
    chamar('equipamento_ver', { id }).then((r) => (e = r), tratarErro);
    chamar('equipamento_laudo_listar', { equipamento_id: id }).then((l) => (laudos = l), tratarErro);
  };
  const laudoDa = (inspecao: number) => laudos.find((l) => l.inspecao_id === inspecao);
  $effect(carregar);

  const abertas = $derived(e?.pendencias.filter((p) => p.aberta) ?? []);
  const abas = $derived([
    { id: 'resumo', rotulo: 'Resumo' },
    { id: 'dados', rotulo: 'Dados' },
    { id: 'inspecoes', rotulo: 'Inspeções', contagem: e?.inspecoes.length },
    { id: 'checklist', rotulo: 'Checklist', contagem: e?.checklist.length },
    // F8-R14: a ART de instalação, o livro, o manual (os documentos do equipamento; vão para o celular)
    { id: 'arquivos', rotulo: 'Arquivos' },
  ]);

  async function arquivar(arq: boolean) {
    if (!e) return;
    const r = await executar('equipamento_arquivar', { id: e.resumo.id, arquivar: arq }, arq ? 'Equipamento arquivado' : 'Equipamento de volta');
    if (r) e = r;
  }
  async function guardarModelo() {
    if (!e) return;
    const t = await executar('equipamento_checklist_para_tipo', { id: e.resumo.id }, 'Checklist guardado como modelo do tipo');
    if (t) carregar();
  }
</script>

<div class="w-full space-y-4 px-6 py-5">
  {#if !e}
    <Carregando />
  {:else}
    {@const r = e.resumo}
    <CabecalhoFicha caminho={[{ rotulo: 'Equipamentos', href: '#/equipamentos' }, { rotulo: r.parceiro_nome, href: `#/clientes/${r.parceiro_id}` }, { rotulo: r.identificacao }]}
      codigo={r.codigo} titulo={r.identificacao}
      situacao={r.arquivado ? { texto: 'arquivado', tom: 'cinza' } : r.situacao ? { texto: SITUACAO[r.situacao][0], tom: SITUACAO[r.situacao][1] } : { texto: 'fora de obra', tom: 'cinza' }}
      principal={r.obra_id && !r.arquivado ? { rotulo: 'Fazer a inspeção', acao: () => ir(`/equipamentos/${r.id}/inspecao`) } : undefined}
      acoes={r.arquivado ? [{ rotulo: 'Desarquivar', acao: () => arquivar(false) }] : [{ rotulo: 'Arquivar', perigo: true, acao: () => arquivar(true) }]}>
      {#snippet detalhe()}
        <span>{r.tipo_nome}</span>{#if r.numero_serie}<span> · série {r.numero_serie}</span>{/if}
        {#if r.obra_nome}<span> · {r.obra_nome}</span>{/if}
        {#if laudos[0]}<span data-ultimo-laudo> · último laudo {laudos[0].codigo}: <Badge texto={CONCLUSAO[laudos[0].dados.conclusao][0]} tom={CONCLUSAO[laudos[0].dados.conclusao][1]} /></span>{/if}
      {/snippet}
    </CabecalhoFicha>

    <Abas {abas} bind:atual={aba} />

    {#if aba === 'resumo'}
      <ObraAtual {e} onmudou={(x) => (e = x)} />
      <div class="t-cartao" data-pendencias>
        <h2 class="mb-2 font-semibold">Pendências abertas</h2>
        {#if abertas.length}
          <ul class="space-y-1">
            {#each abertas as p (p.id)}
              <li class="flex justify-between gap-3 t-texto"><span>{p.texto}</span><span class="t-legenda text-texto-3 whitespace-nowrap">desde {dataBr(p.aberta_em)} · vista {p.historico.length}×</span></li>
            {/each}
          </ul>
        {:else}
          <p class="t-legenda text-texto-3">Nenhuma. O item marcado como não conforme numa inspeção vira pendência e volta em cada inspeção até a correção.</p>
        {/if}
      </div>
    {:else if aba === 'dados'}
      <FichaDados {e} onsalvo={(x) => (e = x)} />
    {:else if aba === 'inspecoes'}
      <div class="t-cartao">
        {#if e.inspecoes.length}
          <table class="tabela" data-inspecoes>
            <thead><tr><th>Data</th><th>Obra</th><th>Respostas</th><th>Relatório</th><th>Laudo</th><th>Código</th></tr></thead>
            <tbody>
              {#each e.inspecoes as i (i.id)}
                <tr class="clicavel" class:opacity-60={i.arquivada} onclick={() => (vendo = i.id)}>
                  <td class="whitespace-nowrap">{dataBr(i.data)}</td>
                  <td class="t-legenda">{i.obra_nome}</td>
                  <td class="t-legenda">
                    <Badge texto="{i.conformes} conformes" tom={RESPOSTA.conforme[1]} />
                    {#if i.nao_conformes}<Badge texto="{i.nao_conformes} não conformes" tom={RESPOSTA.nao_conforme[1]} />{/if}
                  </td>
                  <td class="t-legenda">{i.documento_id ? 'PDF' : ''}</td>
                  <td class="t-legenda" onclick={(ev) => ev.stopPropagation()}>
                    {#if laudoDa(i.id)}
                      {@const l = laudoDa(i.id)!}
                      <a class="font-mono underline" href="#/equipamentos/inspecoes/{i.id}/laudo" data-laudo-da-inspecao={i.id}>{l.codigo}</a>
                      <Badge texto={CONCLUSAO[l.dados.conclusao][0]} tom={CONCLUSAO[l.dados.conclusao][1]} />
                    {/if}
                  </td>
                  <td class="font-mono t-legenda">{i.codigo}{#if i.arquivada} (arquivada){/if}</td>
                </tr>
              {/each}
            </tbody>
          </table>
        {:else}
          <p class="t-legenda text-texto-3">Nenhuma inspeção ainda. Faça pelo celular (Eng Campo) ou por "Fazer a inspeção".</p>
        {/if}
      </div>
    {:else if aba === 'arquivos'}
      <DocumentosDe alvo="equipamento" id={e.resumo.id} nome={e.resumo.identificacao} />
    {:else}
      <div class="t-cartao space-y-2" data-checklist>
        <p class="t-legenda text-texto-2">{e.checklist_do_tipo ? `A próxima inspeção começa pelo modelo do tipo ${e.tipo.dados.nome}.` : 'O checklist deste equipamento (o da última inspeção): a próxima começa por ele.'}</p>
        <ol class="list-decimal space-y-1 pl-6 t-texto">{#each e.checklist as c (c.id)}<li>{c.texto}</li>{/each}</ol>
        {#if !e.checklist_do_tipo}<button class="btn" onclick={guardarModelo}>Guardar como modelo do tipo {e.tipo.dados.nome}</button>{/if}
      </div>
    {/if}
  {/if}
</div>

<VerInspecao bind:id={vendo} onmudou={carregar} />
