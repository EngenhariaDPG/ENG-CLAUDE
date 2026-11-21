<script lang="ts">
  // Passo "Empresa" do assistente da primeira abertura (F7-R05): o mínimo que sai nos orçamentos.
  // Com a integração ligada, o que o Eng CRM tem preenche os campos vazios ("Use os dados do Eng CRM
  // na empresa"). O resto (impostos, ISS, rodapé) fica em Dados da empresa.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { Empresa, RegimeTributario } from '../../gerado/api';
  import { mascaraCnpj, UFS } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  const REGIMES: [RegimeTributario, string][] = [['simples', 'Simples Nacional'], ['presumido', 'Lucro presumido'], ['real', 'Lucro real'], ['mei', 'MEI']];
  let d = $state<Empresa | null>(null);
  let doCrm = $state(false);
  let erro = $state('');

  /** Os dados do Eng CRM por cima dos campos vazios (o que já está preenchido aqui fica). */
  function comOsDoCrm(e: Empresa, c: { razao_social: string; nome_fantasia: string | null; cnpj: string | null; crea: string | null; responsavel: string | null; cidade: string | null; uf: string | null }): Empresa {
    const vazio = (v: string | null | undefined) => !v || !v.trim();
    return {
      ...e,
      razao_social: vazio(e.razao_social) ? c.razao_social : e.razao_social,
      nome_fantasia: vazio(e.nome_fantasia) ? c.nome_fantasia : e.nome_fantasia,
      cnpj: vazio(e.cnpj) ? c.cnpj : e.cnpj,
      registro_crea: vazio(e.registro_crea) ? c.crea : e.registro_crea,
      responsavel_tecnico: vazio(e.responsavel_tecnico) ? c.responsavel : e.responsavel_tecnico,
      cidade: vazio(e.cidade) ? c.cidade : e.cidade,
      uf: vazio(e.uf) ? c.uf : e.uf,
    };
  }

  onMount(async () => {
    try {
      let e = await chamar('empresa_ver');
      const integ = await chamar('integracao_ver').catch(() => null);
      if (integ?.conexao.ligada) {
        const c = await chamar('crm_empresa').catch(() => null);
        if (c?.dados.razao_social) {
          e = comOsDoCrm(e, c.dados);
          doCrm = true;
        }
      }
      d = e;
    } catch (e) {
      tratarErro(e);
    }
  });

  /** Grava a empresa; devolve se pode seguir (a razão social é obrigatória). */
  export async function salvar(): Promise<boolean> {
    if (!d) return false;
    if (!d.razao_social.trim()) {
      erro = 'Preencha a razão social: ela sai nos orçamentos.';
      return false;
    }
    erro = '';
    try {
      d = await chamar('empresa_salvar', { dados: d });
      return true;
    } catch (e) {
      tratarErro(e);
      return false;
    }
  }
</script>

{#if !d}
  <Carregando />
{:else}
  {#if doCrm}<p class="mb-3 rounded-[2px] border border-azul/30 bg-azul-suave px-3 py-2 t-legenda text-azul" data-do-crm>Os dados vieram do Eng CRM. Confira e siga.</p>{/if}
  <div class="grid grid-cols-2 gap-x-4 gap-y-3">
    <Campo rotulo="Razão social" obrigatorio erro={erro || undefined} classe="col-span-2"><input class="input" bind:value={d.razao_social} /></Campo>
    <Campo rotulo="Nome fantasia"><input class="input" value={d.nome_fantasia ?? ''} oninput={(e) => (d!.nome_fantasia = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="CNPJ"><input class="input" value={d.cnpj ? mascaraCnpj(d.cnpj) : ''} oninput={(e) => (d!.cnpj = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="Registro no CREA"><input class="input" value={d.registro_crea ?? ''} oninput={(e) => (d!.registro_crea = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="Responsável técnico"><input class="input" value={d.responsavel_tecnico ?? ''} oninput={(e) => (d!.responsavel_tecnico = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="Cidade"><input class="input" value={d.cidade ?? ''} oninput={(e) => (d!.cidade = e.currentTarget.value || null)} /></Campo>
    <Campo rotulo="UF">
      <select class="input" value={d.uf ?? ''} onchange={(e) => (d!.uf = e.currentTarget.value || null)}>
        <option value="">—</option>{#each UFS as u (u)}<option value={u}>{u}</option>{/each}
      </select>
    </Campo>
    <Campo rotulo="Regime tributário" classe="col-span-2">
      <select class="input" bind:value={d.regime_tributario}>{#each REGIMES as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
    </Campo>
  </div>
{/if}
