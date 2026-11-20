<script lang="ts">
  // Dados da própria empresa: saem nos orçamentos, propostas, contratos e relatórios; o regime
  // tributário e o ISS guiam o cálculo dos impostos no orçamento (a partir da 0.3). As regras de
  // validação estão no servidor (`eng-erp-cadastro`, `empresa::conferir`); aqui só o formulário.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { Empresa, RegimeTributario } from '../gerado/api';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import { mascaraCnpj } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  const REGIMES: [RegimeTributario, string][] = [
    ['simples', 'Simples Nacional'],
    ['presumido', 'Lucro presumido'],
    ['real', 'Lucro real'],
    ['mei', 'MEI'],
  ];

  let d = $state<Empresa | null>(null);
  onMount(async () => {
    try {
      d = await chamar('empresa_ver');
    } catch (e) {
      tratarErro(e);
    }
  });

  const form = new Formulario(async () => {
    if (!d) return;
    const pct = (v: string | null) => (v ? String(v).replace(',', '.') : null);
    d = await chamar('empresa_salvar', { dados: { ...d, aliquota_iss: pct(d.aliquota_iss), impostos_percentual: pct(d.impostos_percentual) } });
    toast.ok('Dados da empresa salvos');
  });
  const erro = (campo: string) => (form.erro === campo ? 'Confira este campo' : undefined);

  // Com o Eng CRM ligado, os dados da empresa vêm de lá a cada conversa (1.6, F5-R06,
  // docs/acabamento/fase-5.md; `eng-erp-integracao`, `v2::escritorio`): o botão "Trazer do Eng CRM"
  // saiu. O que lá está vazio não apaga o daqui; regime, ISS e impostos são só do ERP.
  let doCrm = $state(false);
  onMount(() => {
    chamar('integracao_ver').then((t) => (doCrm = t.conexao.ligada), () => {});
  });
</script>

<div class="w-full px-6 py-5">
  <div class="mb-1 flex items-center gap-3">
    <h1 class="text-lg font-semibold">Dados da empresa</h1>
  </div>
  <p class="mb-4 text-[13px] text-texto-2">Saem nos orçamentos, nas propostas, nos contratos e nos relatórios. O regime tributário e o ISS guiam os impostos do orçamento.</p>
  {#if doCrm}
    <p class="mb-4 rounded-[2px] border border-borda bg-superficie-2 px-3 py-2 text-[12px] text-texto-2" data-do-crm>
      Com o Eng CRM ligado, o nome, o CNPJ, o CREA, o responsável, o contato e o endereço vêm de lá a cada conversa. Mude no Eng CRM; o regime, o ISS e os impostos são só daqui.
    </p>
  {/if}
  {#if !d}
    <Carregando />
  {:else}
    <form class="card" onsubmit={(e) => { e.preventDefault(); form.enviar(); }}>
      <div class="grade-form p-4">
        <Campo rotulo="Razão social" obrigatorio erro={erro('razao_social')} classe="inteiro"><input class="input" bind:value={d.razao_social} /></Campo>
        <Campo rotulo="Nome fantasia"><input class="input" bind:value={d.nome_fantasia} /></Campo>
        <Campo rotulo="CNPJ" erro={erro('cnpj')}><input class="input" value={d.cnpj ? mascaraCnpj(d.cnpj) : ''} oninput={(e) => d && (d.cnpj = e.currentTarget.value)} /></Campo>
        <Campo rotulo="Registro no CREA"><input class="input" bind:value={d.registro_crea} /></Campo>
        <Campo rotulo="Responsável técnico" dica="Assina as propostas e os relatórios"><input class="input" bind:value={d.responsavel_tecnico} /></Campo>
        <Campo rotulo="Telefone"><input class="input" bind:value={d.telefone} /></Campo>
        <Campo rotulo="E-mail" erro={erro('email')}><input class="input" type="email" bind:value={d.email} /></Campo>
        <Campo rotulo="Endereço" classe="inteiro"><input class="input" bind:value={d.endereco} /></Campo>
        <Campo rotulo="Cidade"><input class="input" bind:value={d.cidade} /></Campo>
        <Campo rotulo="UF" erro={erro('uf')}><input class="input w-20 uppercase" maxlength="2" bind:value={d.uf} /></Campo>
      </div>
      <div class="border-t border-borda px-4 pt-3 text-[12px] font-medium tracking-wide text-texto-3 uppercase">Impostos</div>
      <div class="grade-form p-4">
        <Campo rotulo="Regime tributário">
          <select class="input" bind:value={d.regime_tributario}>
            {#each REGIMES as [v, r] (v)}<option value={v}>{r}</option>{/each}
          </select>
        </Campo>
        {#if d.regime_tributario === 'simples'}
          <Campo rotulo="Anexo do Simples" erro={erro('anexo_simples')} dica="III ou V, conforme o fator R">
            <select class="input" bind:value={d.anexo_simples}>
              <option value={null}>—</option><option value="III">Anexo III</option><option value="V">Anexo V</option>
            </select>
          </Campo>
        {/if}
        <Campo rotulo="ISS do município (%)" erro={erro('aliquota_iss')} dica="De 2% a 5%"><input class="input w-28" inputmode="decimal" bind:value={d.aliquota_iss} /></Campo>
        <Campo rotulo="Impostos sobre o preço (%)" erro={erro('impostos_percentual')} dica="A % efetiva que você paga sobre a nota (no Simples, a do DAS). Vira a sugestão de cada orçamento.">
          <input class="input w-28" inputmode="decimal" bind:value={d.impostos_percentual} />
        </Campo>
        <Campo rotulo="Rodapé dos documentos" dica="Dados bancários, PIX, observações" classe="inteiro"><textarea class="input" rows="3" bind:value={d.texto_rodape}></textarea></Campo>
      </div>
      <div class="flex justify-end border-t border-borda p-3">
        <button class="btn btn-primario" disabled={form.salvando}>{form.salvando ? 'Salvando…' : 'Salvar'}</button>
      </div>
    </form>
  {/if}
</div>
