<script lang="ts">
  // O campo "Cliente" das janelas de criar (F6-R04): a lista dos clientes ativos. Travado quando a
  // janela veio da ficha do cliente ou de um projeto (o cliente já está decidido).
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../../api';
  import type { ResumoParceiro } from '../../gerado/api';
  import Campo from '$lib/ui/Campo.svelte';

  let { valor = $bindable(0), travado = false, erro }: { valor?: number; travado?: boolean; erro?: string } = $props();
  let clientes = $state<ResumoParceiro[]>([]);

  onMount(async () => {
    try {
      clientes = await chamar('parceiro_listar', { papel: 'cliente' });
    } catch (e) {
      tratarErro(e);
    }
  });
</script>

<Campo rotulo="Cliente" obrigatorio {erro} classe="inteiro">
  <select class="input" disabled={travado} value={valor ? String(valor) : ''} onchange={(e) => (valor = Number(e.currentTarget.value))}>
    <option value="">Escolha o cliente…</option>
    {#each clientes as c (c.id)}<option value={String(c.id)}>{c.nome_fantasia || c.nome}</option>{/each}
  </select>
</Campo>
