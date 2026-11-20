<script lang="ts">
  // "Novo cliente" na janela curta (F6-R04): o tipo, o CNPJ/CPF, o nome e o papel. Com o CNPJ,
  // "Buscar na Receita" preenche o nome (e o endereço, que aparece na ficha). O aviso de repetido
  // (F3-R05) continua aqui: mostra os parecidos e não impede criar. O telefone, o endereço e os
  // contatos se completam na ficha do cliente, que abre depois de criar.
  import { chamar, tratarErro } from '../../api';
  import type { DadosParceiro, Parecido } from '../../gerado/api';
  import { mascaraCnpj, mascaraTelefone } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Campo from '$lib/ui/Campo.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';
  import AvisoParecidos from './AvisoParecidos.svelte';

  let { aberto = $bindable(false) }: { aberto?: boolean } = $props();
  const VAZIO: DadosParceiro = {
    tipo_pessoa: 'pj', documento: null, nome: '', nome_fantasia: null, cliente: true, fornecedor: false,
    telefone: null, email: null, endereco: null, bairro: null, cidade: null, uf: null, cep: null,
    observacoes: null, situacao_receita: null, contatos: [],
  };
  let d = $state<DadosParceiro>(structuredClone(VAZIO));
  let parecidos = $state<Parecido[]>([]);
  let consultando = $state(false);

  $effect(() => {
    if (!aberto) return;
    form.limpar();
    d = structuredClone(VAZIO);
    parecidos = [];
  });

  /** Os cadastros com o mesmo nome ou documento (F3-R05), ao sair do campo. */
  async function procurarParecidos() {
    if (!d.nome.trim() && !d.documento) return;
    parecidos = await chamar('parceiro_parecidos', { nome: d.nome, documento: d.documento }).catch(() => []);
  }

  /** Preenche com os dados públicos da Receita (o papel continua o escolhido). */
  async function buscarNaReceita() {
    if (!d.documento) return;
    consultando = true;
    try {
      const s = (await chamar('parceiro_consultar_cnpj', { cnpj: d.documento })).sugestao;
      d = { ...s, telefone: s.telefone ? mascaraTelefone(s.telefone) : null, cliente: d.cliente, fornecedor: d.fornecedor, contatos: [], observacoes: null };
      procurarParecidos();
    } catch (e) {
      tratarErro(e);
    } finally {
      consultando = false;
    }
  }

  const form = new Formulario(async () => {
    const salvo = await chamar('parceiro_salvar', { id: null, dados: d });
    toast.ok('Cadastro criado');
    aberto = false;
    ir(`/clientes/${salvo.id}`);
  });
</script>

<FormModal bind:aberto titulo="Novo cliente ou fornecedor" {form} rotulo="Criar o cadastro" rotuloSalvando="Criando…">
  <Campo rotulo="Tipo">
    <select class="input" bind:value={d.tipo_pessoa}><option value="pj">Empresa (CNPJ)</option><option value="pf">Pessoa (CPF)</option></select>
  </Campo>
  <Campo rotulo={d.tipo_pessoa === 'pj' ? 'CNPJ' : 'CPF'} erro={form.de('documento', 'Confira o número')}>
    <div class="flex gap-2">
      <input class="input" value={d.documento ? (d.tipo_pessoa === 'pj' ? mascaraCnpj(d.documento) : d.documento) : ''}
        oninput={(e) => (d.documento = e.currentTarget.value || null)} onblur={procurarParecidos} />
      {#if d.tipo_pessoa === 'pj'}
        <button type="button" class="btn shrink-0" disabled={consultando || !d.documento} onclick={buscarNaReceita}>{consultando ? 'Buscando…' : 'Buscar na Receita'}</button>
      {/if}
    </div>
  </Campo>
  <Campo rotulo={d.tipo_pessoa === 'pj' ? 'Razão social' : 'Nome completo'} obrigatorio erro={form.de('nome', 'Preencha o nome')} classe="inteiro">
    <input class="input" bind:value={d.nome} onblur={procurarParecidos} />
  </Campo>
  <Campo rotulo="Papel" erro={form.de('cliente', 'Marque cliente, fornecedor ou os dois')} classe="inteiro">
    <div class="flex gap-4 pt-1.5">
      <label class="flex items-center gap-2"><input type="checkbox" bind:checked={d.cliente} /> Cliente</label>
      <label class="flex items-center gap-2"><input type="checkbox" bind:checked={d.fornecedor} /> Fornecedor</label>
    </div>
  </Campo>
  <AvisoParecidos {parecidos} onabrir={() => (aberto = false)} />
</FormModal>
