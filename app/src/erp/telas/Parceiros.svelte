<script lang="ts">
  // Clientes e fornecedores: a lista com busca (nome, fantasia ou CNPJ/CPF), o filtro do papel e os
  // arquivados. Clicar na linha abre o cadastro; "Novo" abre um em branco (com a consulta do CNPJ).
  import { untrack } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoParceiro } from '../gerado/api';
  import { cnpj as fmtCnpj, telefone as fmtTelefone } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import Abas from '$lib/ui/Abas.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';

  let lista = $state<ResumoParceiro[] | null>(null);
  let busca = $state('');
  let papel = $state('');
  let arquivados = $state(false);

  let espera: ReturnType<typeof setTimeout> | undefined;
  async function carregar() {
    try {
      lista = await chamar('parceiro_listar', { busca, papel, arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  /** a busca espera a pessoa parar de digitar (300 ms) */
  function buscar() {
    clearTimeout(espera);
    espera = setTimeout(carregar, 300);
  }
  // a aba (papel) e "ver arquivados" recarregam a lista; a busca recarrega pelo `buscar`
  $effect(() => {
    void papel;
    void arquivados;
    untrack(carregar);
  });

  /** CNPJ com máscara; CPF como 000.000.000-00 */
  function documento(p: ResumoParceiro): string {
    const d = p.documento ?? '';
    if (p.tipo_pessoa === 'pf' && d.length === 11) return `${d.slice(0, 3)}.${d.slice(3, 6)}.${d.slice(6, 9)}-${d.slice(9)}`;
    return d ? fmtCnpj(d) : '';
  }
</script>

<div class="mx-auto max-w-6xl space-y-3 p-5">
  <div class="flex flex-wrap items-center gap-3">
    <h1 class="text-lg font-semibold">Clientes e fornecedores</h1>
    <div class="ml-auto flex items-center gap-2">
      <input class="input w-72" placeholder="Buscar por nome, fantasia ou CNPJ/CPF" bind:value={busca} oninput={buscar} />
      <a class="btn btn-primario" href="#/clientes/novo">Novo</a>
    </div>
  </div>
  <div class="flex items-end gap-3">
    <Abas abas={[{ id: '', rotulo: 'Todos' }, { id: 'cliente', rotulo: 'Clientes' }, { id: 'fornecedor', rotulo: 'Fornecedores' }]}
      bind:atual={papel} />
    <label class="ml-auto flex items-center gap-2 pb-2 text-[12px] text-texto-2"><input type="checkbox" bind:checked={arquivados} /> Ver arquivados</label>
  </div>

  <section class="card">
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      <Vazio titulo={busca ? 'Nada encontrado' : arquivados ? 'Nenhum arquivado' : 'Nenhum cadastro ainda'}
        texto={busca || arquivados ? '' : 'Cadastre seus clientes e fornecedores. Com o CNPJ, o Eng ERP busca os dados na Receita.'}>
        {#snippet acao()}{#if !busca && !arquivados}<a class="btn btn-primario" href="#/clientes/novo">Cadastrar o primeiro</a>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Nome</th><th>Documento</th><th>Papel</th><th>Contato</th><th>Cidade</th></tr></thead>
          <tbody>
            {#each lista as p (p.id)}
              <tr class="clicavel" onclick={() => ir(`/clientes/${p.id}`)}>
                <td>
                  <div class="font-medium">{p.nome_fantasia ?? p.nome}</div>
                  {#if p.nome_fantasia}<div class="text-[12px] text-texto-3">{p.nome}</div>{/if}
                </td>
                <td class="font-mono text-[12px] whitespace-nowrap">{documento(p)}</td>
                <td class="whitespace-nowrap">
                  {#if p.cliente}<Badge texto="cliente" tom="azul" />{/if}
                  {#if p.fornecedor}<Badge texto="fornecedor" tom="roxo" />{/if}
                </td>
                <td class="text-[12px]">
                  {p.contato_principal ?? ''}
                  {#if p.telefone}<div class="text-texto-3">{fmtTelefone(p.telefone)}</div>{/if}
                </td>
                <td class="text-[12px] whitespace-nowrap">{p.cidade ?? ''}{p.uf ? `/${p.uf}` : ''}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <div class="border-t border-borda px-4 py-2 text-[12px] text-texto-3">{lista.length} {lista.length === 1 ? 'cadastro' : 'cadastros'}{lista.length === 500 ? ' (os 500 primeiros: refine a busca)' : ''}</div>
    {/if}
  </section>
</div>
