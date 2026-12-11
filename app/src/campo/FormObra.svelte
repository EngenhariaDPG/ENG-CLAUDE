<script lang="ts">
  // A ficha da obra no celular (fase 8): a obra nova (F8-R11 passo 2) ou a correção de uma obra (F8-R12
  // passo 3). Grava só no celular, como mudança; o ERP importa depois ("Vindos do celular").
  // Usada sozinha (tela "Nova obra") e dentro do equipamento novo (`embutida`: sem os botões).
  // Fase 15 (F15-R03): "Usar a minha localização" guarda o ponto do GPS e, com internet, preenche o endereço, a
  // cidade e a UF do ponto (o Denys confere). Sem internet, fica só o ponto.
  // Fase 18 (F18-R04): o relatório da obra: completo (o padrão) ou só a parte da obra.
  import type { DadosObra } from '../erp/gerado/api';
  import { arredondar, enderecoDoPonto, lerPonto } from './gps';
  import { textoDoErro } from './nativo';

  let {
    dados = $bindable(),
    embutida = false,
    onsalvar,
    oncancelar,
  }: { dados: DadosObra; embutida?: boolean; onsalvar?: () => void; oncancelar?: () => void } = $props();

  // campos de texto: vazio vira `null` na hora de gravar (a conferência do ERP faz o mesmo)
  const campos: [keyof DadosObra, string, string][] = [
    ['endereco', 'Endereço', 'Rua e número'],
    ['cidade', 'Cidade', ''],
    ['uf', 'UF', 'MG'],
    ['construtora', 'Construtora', 'Quem alugou o equipamento'],
    ['contato_nome', 'Contato no canteiro', 'Nome'],
    ['contato_telefone', 'Telefone do contato', '(32) 90000-0000'],
    // F9-R01: o número do Cadastro Nacional de Obras (o ERP confere a situação na Receita)
    ['cno', 'Número do CNO', '00.000.00000/00'],
  ];

  /** O que o GPS está fazendo, para a tela (vazio = nada). */
  let gps = $state<{ tipo: 'lendo' | 'ok' | 'aviso' | 'erro'; texto: string } | null>(null);

  /** Lê o ponto, guarda na obra e, com internet, preenche o endereço (F15-R03 passos 2 a 5). */
  async function usarLocalizacao() {
    gps = { tipo: 'lendo', texto: 'Lendo o GPS…' };
    try {
      const p = await lerPonto();
      dados.latitude = arredondar(p.latitude);
      dados.longitude = arredondar(p.longitude);
      gps = { tipo: 'lendo', texto: 'Ponto guardado. Buscando o endereço…' };
      const e = await enderecoDoPonto(p);
      if (!e) {
        gps = { tipo: 'aviso', texto: 'Ponto guardado. Sem internet agora: o endereço fica para depois (digite ou busque de novo).' };
        return;
      }
      if (e.endereco) dados.endereco = e.endereco;
      if (e.cidade) dados.cidade = e.cidade;
      if (e.uf) dados.uf = e.uf;
      gps = { tipo: 'ok', texto: 'Endereço do GPS preenchido: confira antes de salvar.' };
    } catch (x) {
      gps = { tipo: 'erro', texto: textoDoErro(x) };
    }
  }
  function tirarPonto() {
    dados.latitude = null;
    dados.longitude = null;
    gps = null;
  }
  const COR = { lendo: 'text-texto-2', ok: 'text-ok', aviso: 'text-alerta', erro: 'text-perigo' };
</script>

<div class="space-y-2" data-form-obra>
  <label class="block t-legenda text-texto-2">Nome da obra
    <input class="input mt-1 w-full" bind:value={dados.nome} placeholder="Residencial Exemplo, torre B" data-obra-nome />
  </label>
  <div class="space-y-1 rounded-[4px] border border-borda p-2" data-gps>
    <button class="btn min-h-11 w-full justify-center" disabled={gps?.tipo === 'lendo'} onclick={usarLocalizacao} data-usar-gps>
      {gps?.tipo === 'lendo' ? 'Lendo o GPS…' : dados.latitude != null ? 'Ler a localização de novo' : 'Usar a minha localização'}</button>
    {#if dados.latitude != null && dados.longitude != null}
      <p class="flex items-center justify-between gap-2 t-legenda text-texto-2" data-ponto-gps>
        <span>Ponto do GPS: {dados.latitude.toFixed(6)}, {dados.longitude.toFixed(6)}</span>
        <button class="text-perigo" onclick={tirarPonto}>Tirar</button>
      </p>
    {/if}
    {#if gps}<p class="t-legenda {COR[gps.tipo]}" role="status" data-gps-situacao={gps.tipo}>{gps.texto}</p>{/if}
  </div>
  {#each campos as [chave, rotulo, dica] (chave)}
    <label class="block t-legenda text-texto-2">{rotulo}
      <input class="input mt-1 w-full" value={dados[chave] ?? ''} placeholder={dica} data-obra={chave}
        oninput={(e) => (dados[chave] = (e.currentTarget.value || null) as never)} />
    </label>
  {/each}
  <label class="block t-legenda text-texto-2">Relatório da obra
    <select class="input mt-1 w-full" value={dados.relatorio_so_da_obra ? 'parte' : 'completo'} data-relatorio-da-obra
      onchange={(e) => (dados.relatorio_so_da_obra = e.currentTarget.value === 'parte')}>
      <option value="completo">Completo</option>
      <option value="parte">Só a parte da obra</option>
    </select>
  </label>
  {#if !embutida}
    <div class="flex gap-2 pt-2">
      <button class="btn btn-primario min-h-11 flex-1 justify-center" disabled={!dados.nome.trim()} onclick={onsalvar} data-salvar-obra>Salvar no celular</button>
      <button class="btn min-h-11" onclick={oncancelar}>Cancelar</button>
    </div>
  {/if}
</div>
