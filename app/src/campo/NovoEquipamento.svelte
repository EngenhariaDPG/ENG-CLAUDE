<script lang="ts">
  // O equipamento novo no celular (fase 8, F8-R11 passos 3 a 5), sem internet: o dono (um cliente do ERP
  // ou um cliente novo, só com o nome), o tipo, a ficha e, se já está numa obra, a obra (do ERP ou uma
  // nova) com a liberação inicial. Vira mudanças na fila: cliente novo, obra nova, equipamento novo e ida.
  // Depois o RT inspeciona na mesma visita (F8-R11 passo 6).
  import type { DadosObra, EquipamentoDoCelular } from '../erp/gerado/api';
  import { toast } from '$lib/toast.svelte';
  import FormObra from './FormObra.svelte';
  import { mudar, visao } from './nucleo.svelte';
  import { idProvisorio } from './visao';
  import { campo } from './nucleo.svelte';

  let { onpronto, oncancelar }: { onpronto: (id: number) => void; oncancelar: () => void } = $props();

  const v = $derived(visao());
  const hoje = new Date().toLocaleDateString('sv-SE'); // aaaa-mm-dd no fuso do celular

  /** 'novo' = cliente novo (digitado); senão o id do cliente. */
  let cliente = $state('');
  let clienteNovo = $state('');
  let tipo = $state(String(campo.dados?.tipos[0]?.id ?? ''));
  let ficha = $state({ identificacao: '', fabricante: '', modelo: '', numero_serie: '', capacidade: '', observacoes: '' });
  /** '' = fora de obra; 'nova' = obra nova; senão o id da obra. */
  let obra = $state('');
  let obraNova = $state<DadosObra>({ nome: '', endereco: null, cidade: null, uf: null, construtora: null, contato_nome: null, contato_telefone: null, observacoes: null });
  let liberacao = $state(hoje);

  const pronto = $derived(
    !!ficha.identificacao.trim() && !!tipo && (cliente === 'novo' ? !!clienteNovo.trim() : !!cliente) && (obra !== 'nova' || !!obraNova.nome.trim()),
  );
  const ou = (t: string) => (t.trim() ? t.trim() : null);

  async function salvar() {
    try {
      let dono = Number(cliente);
      if (cliente === 'novo') {
        dono = idProvisorio();
        await mudar({ tipo: 'cliente_novo', dados: { local_id: dono, nome: clienteNovo.trim() } });
      }
      let obraId = obra === '' ? null : Number(obra);
      if (obra === 'nova') {
        obraId = idProvisorio();
        await mudar({ tipo: 'obra_nova', dados: { local_id: obraId, obra: $state.snapshot(obraNova) } });
      }
      const id = idProvisorio();
      const e: EquipamentoDoCelular = {
        cliente: dono, tipo_id: Number(tipo), identificacao: ficha.identificacao.trim(), fabricante: ou(ficha.fabricante),
        modelo: ou(ficha.modelo), numero_serie: ou(ficha.numero_serie), capacidade: ou(ficha.capacidade), observacoes: ou(ficha.observacoes),
      };
      await mudar({ tipo: 'equipamento_novo', dados: { local_id: id, equipamento: e } });
      if (obraId != null) await mudar({ tipo: 'ida', dados: { equipamento: id, obra: obraId, liberacao_inicial: liberacao } });
      toast.ok('Equipamento guardado no celular: vai para o ERP na sincronia');
      onpronto(id);
    } catch (e) {
      toast.erro(e instanceof Error ? e.message : String(e));
    }
  }
</script>

<section class="space-y-3" data-novo-equipamento>
  <h1 class="t-pagina font-semibold">Equipamento novo</h1>
  <label class="block t-legenda text-texto-2">Cliente (a locadora dona do equipamento)
    <select class="input mt-1 w-full" bind:value={cliente} data-cliente>
      <option value="" disabled>Escolha</option>
      {#each v.clientes as c (c.id)}<option value={String(c.id)}>{c.nome}{c.id < 0 ? ' (novo)' : ''}</option>{/each}
      <option value="novo">Cliente novo…</option>
    </select>
  </label>
  {#if cliente === 'novo'}
    <input class="input w-full" bind:value={clienteNovo} placeholder="Nome do cliente novo" data-cliente-novo />
  {/if}
  <label class="block t-legenda text-texto-2">Tipo
    <select class="input mt-1 w-full" bind:value={tipo} data-tipo>
      {#each campo.dados?.tipos ?? [] as t (t.id)}<option value={String(t.id)}>{t.dados.nome}</option>{/each}
    </select>
  </label>
  <label class="block t-legenda text-texto-2">Identificação
    <input class="input mt-1 w-full" bind:value={ficha.identificacao} placeholder="Elevador 3" data-identificacao />
  </label>
  {#each [['fabricante', 'Fabricante'], ['modelo', 'Modelo'], ['numero_serie', 'Número de série'], ['capacidade', 'Capacidade']] as [chave, rotulo] (chave)}
    <label class="block t-legenda text-texto-2">{rotulo}
      <input class="input mt-1 w-full" bind:value={ficha[chave as keyof typeof ficha]} data-campo-equipamento={chave} />
    </label>
  {/each}

  <h2 class="pt-2 font-semibold">Onde está</h2>
  <select class="input w-full" bind:value={obra} data-obra-escolha>
    <option value="">Fora de obra (no depósito da locadora)</option>
    {#each v.obras as o (o.id)}<option value={String(o.id)}>{o.dados.nome}{o.id < 0 ? ' (nova)' : ''}</option>{/each}
    <option value="nova">Obra nova…</option>
  </select>
  {#if obra === 'nova'}<FormObra bind:dados={obraNova} embutida />{/if}
  {#if obra !== ''}
    <label class="block t-legenda text-texto-2">Liberação inicial (a periodicidade conta daqui)
      <input class="input mt-1 w-full" type="date" bind:value={liberacao} max={hoje} data-liberacao />
    </label>
  {/if}

  <div class="flex gap-2 pt-2">
    <button class="btn btn-primario min-h-11 flex-1 justify-center" disabled={!pronto} onclick={salvar} data-salvar-equipamento>Salvar no celular</button>
    <button class="btn min-h-11" onclick={oncancelar}>Cancelar</button>
  </div>
</section>
