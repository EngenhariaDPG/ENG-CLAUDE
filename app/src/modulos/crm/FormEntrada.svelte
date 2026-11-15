<script lang="ts" module>
  import type { CanalEntrada } from '$lib/tipos';
  /** Os canais por onde o contato chega, com o nome da tela. */
  export const CANAIS_ENTRADA: Record<CanalEntrada, string> = {
    whatsapp: 'WhatsApp', telefone: 'Telefone', site: 'Formulário do site', email: 'E-mail', instagram: 'Instagram/Facebook',
    google: 'Google (perfil/Maps)', indicacao: 'Indicação', outro: 'Outro',
  };
</script>

<script lang="ts">
  // Registrar um contato que chegou (quem ligou, mandou WhatsApp, foi indicado…).
  import { chamar } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import type { Servico } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  let { aberto = $bindable(false), onsalvo }: { aberto?: boolean; onsalvo: () => void } = $props();

  const vazio = () => ({ canal: 'whatsapp' as CanalEntrada, nome: '', empresa_nome: '', telefone: '', email: '', cidade: '', servico_id: '', mensagem: '', anuncio: '' });
  let d = $state(vazio());
  let servicos = $state<Servico[]>([]);
  $effect(() => {
    if (aberto) {
      d = vazio();
      form.limpar();
      chamar('servico_listar').then((s) => (servicos = s)).catch(() => {});
    }
  });
  const form = new Formulario(async () => {
    const r = await chamar('entrada_registrar', {
      dados: { ...d, servico_id: d.servico_id ? Number(d.servico_id) : null, nome: d.nome || null, empresa_nome: d.empresa_nome || null,
        telefone: d.telefone || null, email: d.email || null, cidade: d.cidade || null, mensagem: d.mensagem || null, anuncio: d.anuncio || null },
    });
    toast.ok(r ? 'Contato registrado; a tarefa de responder está na agenda' : 'Este contato já estava registrado');
    aberto = false;
    onsalvo();
  });
</script>

<FormModal bind:aberto titulo="Registrar contato que chegou" {form} rotulo="Registrar">
  <Campo rotulo="Por onde chegou" obrigatorio erro={form.de('canal', 'Escolha o canal')}>
    <select class="input" bind:value={d.canal}>{#each Object.entries(CANAIS_ENTRADA) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
  </Campo>
  <Campo rotulo="Anúncio ou campanha" dica="ex.: Google Ads PMOC (para medir o custo por venda)"><input class="input" bind:value={d.anuncio} /></Campo>
  <Campo rotulo="Nome" erro={form.de('nome', 'Informe ao menos nome, telefone, e-mail ou mensagem')}><input class="input" bind:value={d.nome} /></Campo>
  <Campo rotulo="Empresa"><input class="input" bind:value={d.empresa_nome} /></Campo>
  <Campo rotulo="Telefone / WhatsApp" erro={form.de('telefone', 'Com DDD')}><input class="input" bind:value={d.telefone} placeholder="(32) 99999-0000" /></Campo>
  <Campo rotulo="E-mail" erro={form.de('email', 'E-mail inválido')}><input class="input" type="email" bind:value={d.email} /></Campo>
  <Campo rotulo="Cidade"><input class="input" bind:value={d.cidade} /></Campo>
  <Campo rotulo="Serviço que pediu">
    <select class="input" bind:value={d.servico_id}><option value="">— não sei ainda —</option>{#each servicos as s (s.id)}<option value={String(s.id)}>{s.nome}</option>{/each}</select>
  </Campo>
  <Campo rotulo="O que pediu" classe="inteiro"><textarea class="input" rows="3" bind:value={d.mensagem}></textarea></Campo>
</FormModal>
