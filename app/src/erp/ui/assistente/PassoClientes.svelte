<script lang="ts">
  // Passo "Clientes" do assistente da primeira abertura (F7-R05). Com o Eng CRM ligado, "Trazer do
  // Eng CRM agora" conversa com ele e os clientes chegam pela integração. Sem ele, cadastre os
  // primeiros aqui com o nome (e o CNPJ, se tiver); o resto se completa na ficha de cada um.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { DadosParceiro, ResumoParceiro } from '../../gerado/api';
  import Campo from '$lib/ui/Campo.svelte';

  let clientes = $state<ResumoParceiro[]>([]);
  let ligado = $state(false);
  let trazendo = $state(false);
  let nome = $state('');
  let documento = $state('');

  async function carregar() {
    clientes = await chamar('parceiro_listar', { papel: 'cliente' });
  }
  onMount(async () => {
    try {
      ligado = !!(await chamar('integracao_ver').catch(() => null))?.conexao.ligada;
      await carregar();
    } catch (e) {
      tratarErro(e);
    }
  });

  /** Conversa com o Eng CRM agora: os clientes de lá chegam pela integração. */
  async function trazer() {
    trazendo = true;
    try {
      await chamar('crm_conversar');
      await carregar();
    } catch (e) {
      tratarErro(e);
    } finally {
      trazendo = false;
    }
  }

  /** Cadastra um cliente com o nome e o documento (o tipo vem do tamanho do número). */
  async function adicionar() {
    if (!nome.trim()) return;
    const num = documento.replace(/\D/g, '');
    const dados: DadosParceiro = {
      tipo_pessoa: num.length === 11 ? 'pf' : 'pj', documento: num || null, nome: nome.trim(), nome_fantasia: null, cliente: true,
      fornecedor: false, telefone: null, email: null, endereco: null, bairro: null, cidade: null, uf: null, cep: null,
      observacoes: null, situacao_receita: null, contatos: [],
    };
    try {
      await chamar('parceiro_salvar', { id: null, dados });
      [nome, documento] = ['', ''];
      await carregar();
    } catch (e) {
      tratarErro(e);
    }
  }

  /** Nada a gravar ao seguir: cada cliente foi gravado ao adicionar. */
  export async function salvar(): Promise<boolean> {
    return true;
  }
</script>

{#if ligado}
  <div class="mb-4 flex items-center gap-3">
    <button class="btn" disabled={trazendo} onclick={trazer}>{trazendo ? 'Trazendo…' : 'Trazer do Eng CRM agora'}</button>
    <span class="t-legenda text-texto-3">A integração está ligada: os clientes do Eng CRM chegam por ela.</span>
  </div>
{/if}
<div class="grid grid-cols-[1fr_200px_auto] items-end gap-3">
  <Campo rotulo="Nome do cliente"><input class="input" bind:value={nome} onkeydown={(e) => e.key === 'Enter' && adicionar()} /></Campo>
  <Campo rotulo="CNPJ ou CPF" dica="opcional"><input class="input" bind:value={documento} /></Campo>
  <button class="btn" onclick={adicionar} disabled={!nome.trim()}>Adicionar</button>
</div>
<p class="mt-4 t-texto" data-clientes>{clientes.length ? `${clientes.length} cliente(s): ${clientes.slice(0, 6).map((c) => c.nome_fantasia || c.nome).join(', ')}${clientes.length > 6 ? '…' : ''}` : 'Nenhum cliente ainda.'}</p>
