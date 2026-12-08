<script lang="ts">
  // A obra nova ou a correção da obra no celular (fase 8; fase 15, F15-R03). A obra nova vira a mudança `obra_nova`;
  // a correção da obra nova que ainda não foi enviada troca a da fila; a da obra do ERP vira `obra_editada`.
  import type { DadosObra, MudancaCampo } from '../erp/gerado/api';
  import { toast } from '$lib/toast.svelte';
  import FormObra from './FormObra.svelte';
  import { textoDoErro } from './nativo';
  import { campo, corrigirNaFila, mudar, novaNaFila, visao } from './nucleo.svelte';
  import { trocar, voltar } from './navegacao.svelte';
  import { idProvisorio } from './visao';

  let { id }: { id: number | null } = $props();
  const atual = visao().obras.find((o) => o.id === id);
  let dados = $state<DadosObra>(
    atual ? (JSON.parse(JSON.stringify(atual.dados)) as DadosObra)
      : { nome: '', endereco: null, cidade: null, uf: null, construtora: null, contato_nome: null, contato_telefone: null, observacoes: null, latitude: null, longitude: null },
  );

  async function salvar() {
    const d = $state.snapshot(dados) as DadosObra;
    try {
      if (id == null) {
        const nova = idProvisorio();
        await mudar({ tipo: 'obra_nova', dados: { local_id: nova, obra: d } });
        toast.ok(campo.pareamento ? 'Obra guardada no celular: vai para o ERP na sincronia' : 'Obra guardada no celular: vai para o ERP ao parear');
        trocar({ nome: 'obra', id: nova });
        return;
      }
      const naFila = id < 0 ? novaNaFila(id) : undefined;
      const nova: MudancaCampo = { tipo: 'obra_nova', dados: { local_id: id, obra: d } };
      if (!(naFila && (await corrigirNaFila(naFila.uuid, nova)))) await mudar({ tipo: 'obra_editada', dados: { obra: id, dados: d } });
      toast.ok('Correção da obra guardada no celular');
      voltar();
    } catch (e) {
      toast.erro(textoDoErro(e));
    }
  }
</script>

<section class="space-y-3" data-nova-obra={id == null ? '' : undefined} data-editar-obra={id ?? undefined}>
  <h1 class="t-pagina font-semibold">{id == null ? 'Obra nova' : `Corrigir ${atual?.dados.nome ?? 'obra'}`}</h1>
  <FormObra bind:dados onsalvar={salvar} oncancelar={voltar} />
</section>
