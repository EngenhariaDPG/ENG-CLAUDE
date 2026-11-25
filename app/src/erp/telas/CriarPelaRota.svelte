<script lang="ts">
  // Os endereços antigos de criar (`#/orcamentos/novo`, `#/clientes/novo`, `#/os/nova/projeto/3`…)
  // continuam valendo (paleta, atalhos, links guardados): abrem a janela curta de criar (F6-R04)
  // sobre a lista, ou sobre o projeto quando vieram dele. O endereço é trocado sem criar um passo
  // no "voltar" do navegador.
  import { onMount } from 'svelte';
  import { criar, type Criavel } from '../criar.svelte';

  let { tipo, projeto = null }: { tipo: Criavel; projeto?: number | null } = $props();
  const LISTA: Record<Criavel, string> = { cliente: '/clientes', projeto: '/projetos', orcamento: '/orcamentos', contrato: '/contratos', os: '/os', equipamento: '/equipamentos', obra: '/obras' };

  // troca o endereço e só depois abre a janela (ela fecha quando a tela muda)
  // (os valores são guardados antes: depois da troca, as props desta tela já são as da lista)
  onMount(() => {
    const [t, p] = [tipo, projeto];
    window.addEventListener('hashchange', () => criar(t, { projeto: p }), { once: true });
    location.replace('#' + (p ? `/projetos/${p}` : LISTA[t]));
  });
</script>
