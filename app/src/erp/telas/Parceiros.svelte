<script lang="ts">
  // Clientes e fornecedores: a lista com busca (nome, fantasia ou CNPJ/CPF), o filtro do papel e os
  // arquivados. Clicar na linha abre o cadastro; "Novo" abre um em branco (com a consulta do CNPJ).
  import { criar } from '../criar.svelte';
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoParceiro } from '../gerado/api';
  import { cnpj as fmtCnpj, telefone as fmtTelefone } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';

  let lista = $state<ResumoParceiro[] | null>(null);
  let busca = $state('');
  let papel = $state('');
  let arquivados = $state(false);

  /** Carrega todos (a busca e "ver arquivados" vão ao servidor); o papel filtra aqui, para as contagens. */
  async function carregar() {
    try {
      lista = await chamar('parceiro_listar', { busca, papel: '', arquivados });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);
  const temPapel = (p: ResumoParceiro, papel: string) => !papel || (papel === 'cliente' ? p.cliente : p.fornecedor);
  const ROTULOS: [string, string][] = [['', 'Todos'], ['cliente', 'Clientes'], ['fornecedor', 'Fornecedores']];
  const abas = $derived(ROTULOS.map(([id, rotulo]) => ({ id, rotulo, contagem: (lista ?? []).filter((p) => temPapel(p, id)).length })));
  const vistos = $derived((lista ?? []).filter((p) => temPapel(p, papel)));

  /** CNPJ com máscara; CPF como 000.000.000-00 */
  function documento(p: ResumoParceiro): string {
    const d = p.documento ?? '';
    if (p.tipo_pessoa === 'pf' && d.length === 11) return `${d.slice(0, 3)}.${d.slice(3, 6)}.${d.slice(6, 9)}-${d.slice(9)}`;
    return d ? fmtCnpj(d) : '';
  }
</script>

<MoldeLista titulo="Clientes e fornecedores" explicacao="Quem compra e quem vende para a empresa, com os contatos. A linha abre o cadastro."
  bind:busca dicaBusca="Buscar por nome, fantasia ou CNPJ/CPF" onbuscar={carregar} {abas} bind:aba={papel}>
  {#snippet filtros()}<label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivados} onchange={carregar} /> Ver arquivados</label>{/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => criar('cliente')}>Novo</button>{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !vistos.length}
      <Vazio titulo={busca ? 'Nada encontrado' : arquivados ? 'Nenhum arquivado' : 'Nenhum cadastro ainda'}
        texto={busca || arquivados ? '' : 'Cadastre seus clientes e fornecedores. Com o CNPJ, o Eng ERP busca os dados na Receita.'}>
        {#snippet acao()}{#if !busca && !arquivados}<button class="btn" onclick={() => criar('cliente')}>Cadastrar o primeiro</button>{/if}{/snippet}
      </Vazio>
    {:else}
      <div class="overflow-x-auto">
        <table class="tabela">
          <thead><tr><th>Nome</th><th>Documento</th><th>Papel</th><th>Contato</th><th>Cidade</th></tr></thead>
          <tbody>
            {#each vistos as p (p.id)}
              <tr class="clicavel" onclick={() => ir(`/clientes/${p.id}`)}>
                <td>
                  <div class="font-medium">{p.nome_fantasia ?? p.nome}</div>
                  {#if p.nome_fantasia}<div class="t-legenda text-texto-3">{p.nome}</div>{/if}
                </td>
                <td class="font-mono t-legenda whitespace-nowrap">{documento(p)}</td>
                <td class="whitespace-nowrap">
                  {#if p.cliente}<Badge texto="cliente" tom="azul" />{/if}
                  {#if p.fornecedor}<Badge texto="fornecedor" tom="cinza" />{/if}
                </td>
                <td class="t-legenda">
                  {p.contato_principal ?? ''}
                  {#if p.telefone}<div class="text-texto-3">{fmtTelefone(p.telefone)}</div>{/if}
                </td>
                <td class="t-legenda whitespace-nowrap">{p.cidade ?? ''}{p.uf ? `/${p.uf}` : ''}</td>
              </tr>
            {/each}
          </tbody>
        </table>
      </div>
      <div class="border-t border-borda px-4 py-2 t-legenda text-texto-3">{vistos.length} {vistos.length === 1 ? 'cadastro' : 'cadastros'}{lista.length === 500 ? ' (os 500 primeiros: refine a busca)' : ''}</div>
    {/if}
</MoldeLista>
