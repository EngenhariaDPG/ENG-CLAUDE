<script lang="ts">
  // Dados do escritório (aparecem no cabeçalho das propostas). Saiu de Configuracoes.svelte na 2.42,
  // quando as Configurações passaram a mostrar uma página por vez (ADR 0049).
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { Escritorio } from '$lib/tipos';
  import { mascaraCnpj, mascaraTelefone, soCnpj } from '$lib/formato';
  import Campo from '$lib/ui/Campo.svelte';
  import CampoValor from '$lib/ui/CampoValor.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  // no assistente da primeira abertura (F7-R06), o "Próximo" grava (pelo `salvar` exportado) e o botão
  // daqui some
  let { noAssistente = false }: { noAssistente?: boolean } = $props();
  let esc = $state<Escritorio | null>(null);
  let erro = $state<string | undefined>();

  onMount(async () => {
    try {
      const e = await chamar('escritorio_ver');
      esc = { ...e, cnpj: mascaraCnpj(e.cnpj ?? ''), telefone: mascaraTelefone(e.telefone ?? '') };
    } catch (e) {
      tratarErro(e);
    }
  });

  let buscandoCnpj = $state(false);
  /** Preenche o que a Receita sabe do CNPJ digitado (o usuário confere e salva). */
  async function buscarCnpj() {
    if (!esc) return;
    buscandoCnpj = true;
    try {
      const r = (await chamar('cnpj_consultar', { cnpj: soCnpj(esc.cnpj) })).dados;
      esc.razao_social = r.razao_social;
      esc.nome_fantasia = r.nome_fantasia ?? esc.nome_fantasia;
      esc.endereco = [r.endereco, r.bairro].filter(Boolean).join(' — ') || esc.endereco;
      esc.cidade = r.cidade ?? esc.cidade;
      esc.uf = r.uf ?? esc.uf;
      if (r.telefone) esc.telefone = mascaraTelefone(r.telefone);
      if (r.email) esc.email = r.email;
      toast.ok(`Dados preenchidos pela Receita (${r.fonte}). Confira e salve.`);
    } catch (e) {
      tratarErro(e);
    } finally {
      buscandoCnpj = false;
    }
  }

  /** Grava os dados do escritório; devolve se gravou (o assistente só segue se gravou). */
  export async function salvar(): Promise<boolean> {
    if (!esc) return false;
    try {
      await chamar('escritorio_salvar', { dados: esc });
      erro = undefined;
      if (!noAssistente) toast.ok('Dados do escritório salvos');
      return true;
    } catch (e) {
      erro = tratarErro(e);
      return false;
    }
  }
</script>

<section class="card mb-4" id="escritorio">
  <div class="card-titulo">Dados do escritório <span class="font-normal text-texto-3">aparecem no cabeçalho das propostas</span></div>
  {#if !esc}
    <Carregando />
  {:else}
    <form class="grade-form p-4" onsubmit={(e) => { e.preventDefault(); salvar(); }}>
      <Campo rotulo="Razão social"><input class="input" bind:value={esc.razao_social} /></Campo>
      <Campo rotulo="Nome fantasia"><input class="input" bind:value={esc.nome_fantasia} /></Campo>
      <Campo rotulo="CNPJ" erro={erro === 'cnpj' ? 'CNPJ inválido' : undefined}>
        <div class="flex gap-2">
          <input class="input font-mono" value={esc.cnpj ?? ''} oninput={(e) => esc && (esc.cnpj = mascaraCnpj((e.target as HTMLInputElement).value))} />
          <button type="button" class="btn shrink-0" disabled={soCnpj(esc.cnpj).length !== 14 || buscandoCnpj} onclick={buscarCnpj}>{buscandoCnpj ? 'Buscando…' : 'Buscar na Receita'}</button>
        </div>
      </Campo>
      <Campo rotulo="Registro CREA"><input class="input" bind:value={esc.crea} placeholder="CREA-MG nº …" /></Campo>
      <Campo rotulo="Responsável técnico (assinatura)"><input class="input" bind:value={esc.responsavel} placeholder="Eng. Fulano de Tal" /></Campo>
      <Campo rotulo="Custo da sua hora" dica="Quanto custa uma hora sua (pró-labore + despesas fixas ÷ horas trabalhadas no mês). Usado na composição do preço das propostas.">
        <CampoValor bind:valor={esc.custo_hora} />
      </Campo>
      <Campo rotulo="Telefone"><input class="input" value={esc.telefone ?? ''} oninput={(e) => esc && (esc.telefone = mascaraTelefone((e.target as HTMLInputElement).value))} /></Campo>
      <Campo rotulo="E-mail" erro={erro === 'email' ? 'E-mail inválido' : undefined}><input class="input" bind:value={esc.email} /></Campo>
      <div class="grid grid-cols-[1fr_72px] gap-3">
        <Campo rotulo="Cidade"><input class="input" bind:value={esc.cidade} /></Campo>
        <Campo rotulo="UF"><input class="input uppercase" maxlength="2" bind:value={esc.uf} /></Campo>
      </div>
      <Campo rotulo="Endereço" classe="inteiro"><input class="input" bind:value={esc.endereco} /></Campo>
      <Campo rotulo="Dados bancários / PIX" classe="inteiro"><textarea class="input" rows="2" bind:value={esc.dados_bancarios}></textarea></Campo>
      <Campo rotulo="Texto padrão das propostas" dica="Aparece logo após o objeto, em toda proposta" classe="inteiro">
        <textarea class="input" rows="3" bind:value={esc.texto_padrao_proposta}></textarea>
      </Campo>
      {#if !noAssistente}<div class="inteiro flex justify-end"><button class="btn btn-primario">Salvar dados do escritório</button></div>{/if}
    </form>
  {/if}
</section>
