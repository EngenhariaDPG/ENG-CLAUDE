<script lang="ts">
  // A ficha da obra (fase 8 do acabamento, F8-R01): a ficha (nome, endereço, construtora, contato no
  // canteiro), os equipamentos que estão nela agora, com a próxima inspeção, e os que já passaram.
  // A obra com equipamentos não se arquiva: marque a saída deles antes.
  // Fase 9: o número do CNO na ficha (F9-R01) e o cartão do Cadastro Nacional de Obras (F9-R02, `NoCno`).
  // Fase 18 (F18-R04): o relatório da obra, completo ou só a parte da obra.
  // Fase 22: o lugar da obra (o mapa, o satélite com a data da foto, as fotos antigas e os dados públicos) e o
  // Raio-X da obra, logo abaixo do CNO.
  import { chamar, executar, tratarErro } from '../api';
  import type { DadosObra, ObraCompleta } from '../gerado/api';
  import { paraErro } from '$lib/canal';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import CabecalhoFicha from '$lib/ui/ficha/CabecalhoFicha.svelte';
  import { cnoFormatado, periodicidade, SITUACAO } from './equipamentos/comum';
  import NoCno from './equipamentos/NoCno.svelte';
  import LugarDaObra from './obra/LugarDaObra.svelte';
  import RaioXObra from './obra/RaioXObra.svelte';

  let { id }: { id?: number } = $props();
  let o = $state<ObraCompleta | null>(null);
  let dados = $state<DadosObra | null>(null);
  let erros = $state<Record<string, string>>({});

  // [F9-R01] o número do CNO aparece com a máscara da Receita; a comparação (o "mudou") é sem ela
  const semMascara = (d: DadosObra) => ({ ...d, cno: d.cno?.replace(/\D/g, '') || null });
  function mostrar(r: ObraCompleta) {
    o = r;
    const d = structuredClone($state.snapshot(r.resumo.dados));
    dados = { ...d, cno: d.cno ? cnoFormatado(d.cno) : d.cno };
  }
  $effect(() => {
    if (id) chamar('obra_ver', { id }).then(mostrar, tratarErro);
  });
  const mudou = $derived(!!o && !!dados && JSON.stringify(semMascara(dados)) !== JSON.stringify(semMascara(o.resumo.dados)));

  async function gravar() {
    if (!o || !dados) return;
    erros = {};
    try {
      mostrar(await chamar('obra_salvar', { id: o.resumo.id, dados }));
      toast.ok('Obra gravada');
    } catch (e) {
      const x = paraErro(e);
      if (x.campo) erros = { [x.campo]: x.message };
      toast.erro(x.message);
    }
  }
  /** O ponto novo (marcado no mapa ou achado pelo endereço) entra no cadastro e no formulário, sem perder o que se
   * está editando: senão, gravar o formulário depois voltaria o ponto antigo. */
  function pontoNovo([lat, lon]: [number, number]) {
    if (o) o.resumo.dados = { ...o.resumo.dados, latitude: lat, longitude: lon };
    if (dados) dados = { ...dados, latitude: lat, longitude: lon };
  }
  async function arquivar(arq: boolean) {
    if (!o) return;
    const r = await executar('obra_arquivar', { id: o.resumo.id, arquivar: arq }, arq ? 'Obra arquivada' : 'Obra de volta');
    if (r) mostrar(r);
  }
</script>

<div class="w-full space-y-4 px-6 py-5">
  {#if !o || !dados}
    <Carregando />
  {:else}
    {@const r = o.resumo}
    <CabecalhoFicha caminho={[{ rotulo: 'Obras', href: '#/obras' }, { rotulo: r.dados.nome }]} titulo={r.dados.nome}
      situacao={r.arquivada ? { texto: 'arquivada', tom: 'cinza' } : { texto: `${r.equipamentos} equipamento(s)`, tom: r.equipamentos ? 'azul' : 'cinza' }}
      acoes={r.arquivada ? [{ rotulo: 'Desarquivar', acao: () => arquivar(false) }] : [{ rotulo: 'Arquivar', perigo: true, acao: () => arquivar(true) }]}>
      {#snippet detalhe()}{#if r.dados.construtora}<span>{r.dados.construtora}</span>{/if}{#if r.dados.cidade}<span> · {r.dados.cidade}</span>{/if}{/snippet}
    </CabecalhoFicha>

    <NoCno numero={r.dados.cno} no_cno={r.no_cno} onconferido={() => chamar('obra_ver', { id: r.id }).then(mostrar, tratarErro)} />

    <LugarDaObra obraId={r.id} onponto={pontoNovo} />
    <RaioXObra obraId={r.id} nome={r.dados.nome} />

    <div class="t-cartao" data-equipamentos-da-obra>
      <h2 class="mb-2 font-semibold">Equipamentos na obra</h2>
      {#if o.equipamentos.length}
        <table class="tabela">
          <thead><tr><th>Equipamento</th><th>Locadora</th><th>Liberação inicial</th><th>Periodicidade</th><th>Próxima inspeção</th></tr></thead>
          <tbody>
            {#each o.equipamentos as e (e.id)}
              <tr class="clicavel" onclick={() => ir(`/equipamentos/${e.id}`)}>
                <td class="font-medium">{e.identificacao} <span class="t-legenda font-normal text-texto-3">{e.tipo_nome}</span></td>
                <td class="t-legenda">{e.parceiro_nome}</td>
                <td class="t-legenda">{e.liberacao_inicial ? dataBr(e.liberacao_inicial) : ''}</td>
                <td class="t-legenda">{periodicidade(e.periodicidade)}</td>
                <td class="t-legenda">{e.proxima ? dataBr(e.proxima) : ''} {#if e.situacao}<Badge texto={SITUACAO[e.situacao][0]} tom={SITUACAO[e.situacao][1]} />{/if}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      {:else}
        <p class="t-legenda text-texto-3">Nenhum agora. Leve um equipamento para cá pela ficha dele ("Levar a uma obra").</p>
      {/if}
      {#if o.anteriores.length}
        <h3 class="mt-4 mb-1 t-legenda font-semibold text-texto-2">Já passaram por aqui</h3>
        <ul class="t-legenda">
          {#each o.anteriores as s (s.id)}<li><a class="hover:underline" href="#/equipamentos/{s.equipamento_id}">{s.equipamento_nome}</a> · {dataBr(s.entrada)} a {s.saida ? dataBr(s.saida) : ''}</li>{/each}
        </ul>
      {/if}
    </div>

    <div class="t-cartao space-y-4">
      <div class="grade-form">
        <Campo rotulo="Nome da obra" obrigatorio erro={erros.nome} classe="inteiro"><input class="input" bind:value={dados.nome} maxlength="160" /></Campo>
        <Campo rotulo="Construtora" dica="A empresa que alugou o equipamento"><input class="input" bind:value={dados.construtora} maxlength="160" /></Campo>
        <Campo rotulo="Endereço"><input class="input" bind:value={dados.endereco} maxlength="300" /></Campo>
        <Campo rotulo="Cidade"><input class="input" bind:value={dados.cidade} maxlength="120" /></Campo>
        <Campo rotulo="UF"><input class="input w-20" bind:value={dados.uf} maxlength="2" /></Campo>
        <Campo rotulo="Contato no canteiro"><input class="input" bind:value={dados.contato_nome} maxlength="120" /></Campo>
        <Campo rotulo="Telefone do contato"><input class="input" bind:value={dados.contato_telefone} maxlength="40" /></Campo>
        <Campo rotulo="Número do CNO" dica="O Cadastro Nacional de Obras da Receita: 00.000.00000/00" erro={erros.cno}><input class="input" bind:value={dados.cno} maxlength="16" placeholder="00.000.00000/00" data-cno /></Campo>
        <Campo rotulo="Relatório da obra" dica="O relatório completo vai sempre para o dono do equipamento.">
          <select class="input" value={dados.relatorio_so_da_obra ? 'parte' : 'completo'} data-relatorio-da-obra
            onchange={(e) => (dados && (dados.relatorio_so_da_obra = e.currentTarget.value === 'parte'))}>
            <option value="completo">Completo</option>
            <option value="parte">Só a parte da obra</option>
          </select></Campo>
        <Campo rotulo="Observações" classe="inteiro"><textarea class="input min-h-20" bind:value={dados.observacoes}></textarea></Campo>
      </div>
      <div class="flex justify-end gap-2">
        <button class="btn" disabled={!mudou} onclick={() => o && mostrar(o)}>Desfazer</button>
        <button class="btn btn-primario" disabled={!mudou} onclick={gravar}>Gravar a obra</button>
      </div>
    </div>
  {/if}
</div>
