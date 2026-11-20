<script lang="ts">
  // Empresas: clientes e prospects, com busca, importação de CSV e navegação pelo teclado (↑↓ e
  // Enter). No molde de lista desde a 2.45 [F6-R02].
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '$lib/api';
  import { aoNovo } from '$lib/atalhos';
  import { ir, rota } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import type { EmpresaLista } from '$lib/tipos';
  import { cnpj, nomeEmpresa, telefone } from '$lib/formato';
  import FormEmpresa from '../FormEmpresa.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';

  const POR_PAGINA = 200;
  let lista = $state<EmpresaLista[] | null>(null);
  let texto = $state('');
  let arquivadas = $state(false);
  let pagina = $state(0);
  let temMais = $state(false);
  let sel = $state(0);
  let novo = $state(rota.consulta.get('novo') === '1');
  let importando = $state(false);
  let arquivoInput: HTMLInputElement | undefined = $state();

  async function carregar(mais = false) {
    try {
      pagina = mais ? pagina + 1 : 0;
      const r = await chamar('empresa_listar', { filtro: { texto, arquivadas, limite: POR_PAGINA, pagina } });
      lista = mais && lista ? [...lista, ...r] : r;
      temMais = r.length === POR_PAGINA;
      if (!mais) sel = 0;
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(() => carregar());
  $effect(() => aoNovo(() => (novo = true)));


  function tecla(e: KeyboardEvent) {
    if (!lista?.length || document.querySelector('[role=dialog]')) return;
    const t = e.target as HTMLElement;
    const noFiltro = t?.id === 'filtro-empresas';
    if (t && (t.tagName === 'INPUT' || t.tagName === 'TEXTAREA') && !noFiltro) return;
    if (e.key === 'ArrowDown') { e.preventDefault(); sel = Math.min(sel + 1, lista.length - 1); rolar(); }
    else if (e.key === 'ArrowUp') { e.preventDefault(); sel = Math.max(sel - 1, 0); rolar(); }
    else if (e.key === 'Enter') { e.preventDefault(); ir(`/empresas/${lista[sel].id}`); }
  }
  function rolar() {
    document.getElementById(`emp-${sel}`)?.scrollIntoView({ block: 'nearest' });
  }

  /** CSV do Excel costuma vir em Windows-1252; tenta UTF-8 primeiro. */
  function decodificar(buf: ArrayBuffer): string {
    try {
      return new TextDecoder('utf-8', { fatal: true }).decode(buf);
    } catch {
      return new TextDecoder('windows-1252').decode(buf);
    }
  }

  async function importar(e: Event) {
    const f = (e.target as HTMLInputElement).files?.[0];
    if (!f) return;
    importando = true;
    try {
      const csv = decodificar(await f.arrayBuffer());
      const r = await chamar('importar_empresas', { csv });
      toast.ok(`${r.importadas} empresas importadas${r.ignoradas ? `, ${r.ignoradas} já existiam` : ''}`);
      if (r.erros.length) toast.erro(`${r.erros.length} linha(s) com erro: ${r.erros.slice(0, 3).join(' | ')}`);
      carregar();
    } catch (err) {
      tratarErro(err);
    } finally {
      importando = false;
      if (arquivoInput) arquivoInput.value = '';
    }
  }
</script>

<svelte:window onkeydown={tecla} />

<MoldeLista titulo="Empresas" idBusca="filtro-empresas"
  explicacao="Clientes e prospects. ↑↓ escolhe a linha e Enter abre a ficha; a linha também abre com um clique."
  bind:busca={texto} dicaBusca="Buscar por nome, CNPJ, cidade ou contato" onbuscar={() => carregar()}>
  {#snippet filtros()}<label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={arquivadas} onchange={() => carregar()} /> Ver arquivadas</label>{/snippet}
  {#snippet outras()}
    <input type="file" accept=".csv,text/csv" class="hidden" bind:this={arquivoInput} onchange={importar} />
    <button class="btn" disabled={importando} onclick={() => arquivoInput?.click()} title="Colunas: razao_social; cnpj; cidade; uf; telefone; email…">
      {importando ? 'Importando…' : 'Importar CSV'}
    </button>
  {/snippet}
  {#snippet acao()}<button class="btn btn-primario" onclick={() => (novo = true)}>Nova empresa <span class="kbd ml-1 border-sobre-cor/30 bg-sobre-cor/10 text-sobre-cor">N</span></button>{/snippet}
  {#snippet resumo()}{#if lista}{lista.length}{temMais ? '+' : ''} empresas{/if}{/snippet}
    {#if !lista}
      <Carregando />
    {:else if !lista.length}
      {#if texto}
        <Vazio titulo="Nenhuma empresa encontrada" texto="Tente outro termo ou limpe o filtro." />
      {:else}
        <Vazio titulo="Nenhuma empresa ainda" texto="Cadastre seu primeiro cliente ou importe uma planilha CSV.">
          {#snippet acao()}<button class="btn" onclick={() => (novo = true)}>Cadastrar primeira empresa</button>{/snippet}
        </Vazio>
      {/if}
    {:else}
      <div class="max-h-[calc(100vh-220px)] overflow-y-auto">
        <table class="tabela">
          <thead><tr><th>Empresa</th><th>CNPJ</th><th>Cidade</th><th>Contato</th><th>Telefone</th><th class="num">Oport. abertas</th></tr></thead>
          <tbody>
            {#each lista as e, i (e.id)}
              <tr id="emp-{i}" class="clicavel {i === sel ? 'selecionada' : ''} {e.arquivado_em ? 'opacity-50' : ''}"
                onclick={() => ir(`/empresas/${e.id}`)} onmouseenter={() => (sel = i)}>
                <td>
                  <div class="font-medium">{nomeEmpresa(e)}</div>
                  <div class="t-legenda text-texto-3">{e.codigo}{e.nome_fantasia ? ' · ' + e.razao_social : ''}{e.segmento ? ' · ' + e.segmento : ''}</div>
                </td>
                <td class="font-mono t-legenda whitespace-nowrap">{cnpj(e.cnpj) || '—'}</td>
                <td class="whitespace-nowrap">{e.cidade ?? '—'}{e.uf ? '/' + e.uf : ''}</td>
                <td>{e.contato_principal ?? '—'}</td>
                <td class="whitespace-nowrap">{telefone(e.telefone) || '—'}</td>
                <td class="num">{e.oportunidades_abertas || ''}</td>
              </tr>
            {/each}
          </tbody>
        </table>
        {#if temMais}<div class="p-3 text-center"><button class="btn btn-sm" onclick={() => carregar(true)}>Carregar mais</button></div>{/if}
      </div>
    {/if}
</MoldeLista>

<FormEmpresa bind:aberto={novo} onsalvo={(e) => ir(`/empresas/${e.id}`)} />
