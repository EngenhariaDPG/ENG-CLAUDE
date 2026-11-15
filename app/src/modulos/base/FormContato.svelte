<script lang="ts">
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import { chamar } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { mascaraTelefone } from '$lib/formato';
  import type { Contato } from '$lib/tipos';

  let { aberto = $bindable(false), empresaId, contato = null, onsalvo }:
    { aberto?: boolean; empresaId: number; contato?: Contato | null; onsalvo?: (c: Contato) => void } = $props();

  let d = $state({ nome: '', cargo: '', telefone: '', whatsapp: '', email: '', principal: false });

  $effect(() => {
    if (aberto) {
      form.limpar();
      d = contato
        ? { nome: contato.nome, cargo: contato.cargo ?? '', telefone: mascaraTelefone(contato.telefone ?? ''),
            whatsapp: mascaraTelefone(contato.whatsapp ?? ''), email: contato.email ?? '', principal: contato.principal }
        : { nome: '', cargo: '', telefone: '', whatsapp: '', email: '', principal: false };
    }
  });

  const form = new Formulario(async () => {
    const r = await chamar('contato_salvar', { id: contato?.id ?? null, dados: { ...d, empresa_id: empresaId } });
    toast.ok('Contato salvo');
    aberto = false;
    onsalvo?.(r);
  });
  const tel = (e: Event) => mascaraTelefone((e.target as HTMLInputElement).value);
</script>

<FormModal bind:aberto titulo={contato ? 'Editar contato' : 'Novo contato'} {form}>
  <Campo rotulo="Nome" obrigatorio erro={form.de('nome', 'Obrigatório')}><input class="input" bind:value={d.nome} /></Campo>
  <Campo rotulo="Cargo"><input class="input" bind:value={d.cargo} placeholder="Técnico de segurança, compras…" /></Campo>
  <Campo rotulo="Telefone"><input class="input" value={d.telefone} oninput={(e) => (d.telefone = tel(e))} /></Campo>
  <Campo rotulo="WhatsApp"><input class="input" value={d.whatsapp} oninput={(e) => (d.whatsapp = tel(e))} /></Campo>
  <Campo rotulo="E-mail" classe="inteiro" erro={form.de('email', 'E-mail inválido')}><input class="input" type="email" bind:value={d.email} /></Campo>
  <label class="inteiro flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={d.principal} /> Contato principal</label>
</FormModal>
