<script lang="ts">
  // O cadastro do cliente no celular (fase 15, F15-R02): o nome, o CNPJ, o telefone, o e-mail, a cidade e a UF.
  // O cliente novo vira a mudança `cliente_novo`; a correção do que ainda não foi enviado troca a da fila; a do
  // cliente do ERP (ou do que já foi enviado) vira a mudança `cliente_editado`. O celular não guarda CPF.
  import type { ContatoDoCliente, MudancaCampo } from '../erp/gerado/api';
  import { toast } from '$lib/toast.svelte';
  import { textoDoErro } from './nativo';
  import { campo, corrigirNaFila, mudar, novaNaFila, visao } from './nucleo.svelte';
  import { trocar, voltar } from './navegacao.svelte';
  import { cnpjComMascara, cnpjLimpo } from './texto';
  import { idProvisorio } from './visao';

  let { id }: { id: number | null } = $props();
  const atual = visao().clientes.find((c) => c.id === id);
  let f = $state({
    nome: atual?.nome ?? '', cnpj: atual?.cnpj ? cnpjComMascara(atual.cnpj) : '', telefone: atual?.telefone ?? '',
    email: atual?.email ?? '', cidade: atual?.cidade ?? '', uf: atual?.uf ?? '',
  });
  const ou = (t: string) => (t.trim() ? t.trim() : null);

  /** O que ainda impede salvar (vazio = pode). */
  const problema = $derived(
    !f.nome.trim() ? 'Diga o nome do cliente'
      : f.cnpj.trim() && !cnpjLimpo(f.cnpj) ? 'O CNPJ tem 14 números'
        : f.email.trim() && !f.email.includes('@') ? 'O e-mail não parece certo'
          : f.uf.trim() && f.uf.trim().length !== 2 ? 'A UF tem duas letras' : '',
  );

  async function salvar() {
    const contato: ContatoDoCliente = {
      cnpj: f.cnpj.trim() ? cnpjLimpo(f.cnpj) : null, telefone: ou(f.telefone), email: ou(f.email), cidade: ou(f.cidade), uf: ou(f.uf)?.toUpperCase() ?? null,
    };
    const nome = f.nome.trim();
    try {
      if (id == null) {
        const novo = idProvisorio();
        await mudar({ tipo: 'cliente_novo', dados: { local_id: novo, nome, contato } });
        toast.ok(campo.pareamento ? 'Cliente guardado no celular: vai para o ERP na sincronia' : 'Cliente guardado no celular: vai para o ERP ao parear');
        trocar({ nome: 'cliente', id: novo });
        return;
      }
      // o cliente novo que ainda não foi enviado: muda o da fila
      const naFila = id < 0 ? novaNaFila(id) : undefined;
      const nova: MudancaCampo = { tipo: 'cliente_novo', dados: { local_id: id, nome, contato } };
      if (!(naFila && (await corrigirNaFila(naFila.uuid, nova)))) {
        await mudar({ tipo: 'cliente_editado', dados: { cliente: id, nome, contato } });
      }
      toast.ok('Correção do cliente guardada no celular');
      voltar();
    } catch (e) {
      toast.erro(textoDoErro(e));
    }
  }
</script>

<section class="space-y-2" data-form-cliente>
  <h1 class="t-pagina font-semibold">{id == null ? 'Cliente novo' : `Corrigir ${atual?.nome ?? 'cliente'}`}</h1>
  <label class="block t-legenda text-texto-2">Nome (o nome fantasia, se tiver)
    <input class="input mt-1 w-full" bind:value={f.nome} maxlength="200" data-cliente-nome /></label>
  <label class="block t-legenda text-texto-2">CNPJ
    <input class="input mt-1 w-full" bind:value={f.cnpj} inputmode="numeric" placeholder="00.000.000/0000-00" data-cliente-campo="cnpj" /></label>
  <label class="block t-legenda text-texto-2">Telefone
    <input class="input mt-1 w-full" bind:value={f.telefone} type="tel" placeholder="(32) 90000-0000" data-cliente-campo="telefone" /></label>
  <label class="block t-legenda text-texto-2">E-mail
    <input class="input mt-1 w-full" bind:value={f.email} type="email" inputmode="email" data-cliente-campo="email" /></label>
  <div class="grid grid-cols-[1fr_5rem] gap-2">
    <label class="block t-legenda text-texto-2">Cidade
      <input class="input mt-1 w-full" bind:value={f.cidade} data-cliente-campo="cidade" /></label>
    <label class="block t-legenda text-texto-2">UF
      <input class="input mt-1 w-full uppercase" bind:value={f.uf} maxlength="2" data-cliente-campo="uf" /></label>
  </div>
  {#if problema && f.nome.trim()}<p class="t-legenda text-alerta">{problema}</p>{/if}
  <div class="flex gap-2 pt-2">
    <button class="btn btn-primario min-h-11 flex-1 justify-center" disabled={!!problema} onclick={salvar} data-salvar-cliente>Salvar no celular</button>
    <button class="btn min-h-11" onclick={voltar}>Cancelar</button>
  </div>
</section>
