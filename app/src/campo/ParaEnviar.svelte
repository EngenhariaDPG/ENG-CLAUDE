<script lang="ts">
  // O que espera o envio ao ERP (fase 8; fase 13: o aviso do modo sem computador): as inspeções da fila, com o
  // relatório em PDF, e as mudanças, cada uma com a situação. No Wi-Fi do escritório, "Sincronizar" manda tudo e baixa
  // a cópia nova. Fase 15: a inspeção abre a tela dela (ver, PDF e corrigir).
  import { data as dataBr } from '$lib/formato';
  import { toast } from '$lib/toast.svelte';
  import { compartilhar, gerarPdf, textoDoErro } from './nativo';
  import { campo, visao, type NaFila } from './nucleo.svelte';
  import { ir } from './navegacao.svelte';
  import { montarRelatorio } from './relatorio';
  import { sincronizarAgora } from './sincronia';
  import { descrever } from './visao';

  const v = $derived(visao());
  const semComputador = $derived(!campo.pareamento && !!campo.dados);
  const nomeDe = (id: number) => v.equipamentos.find((e) => e.resumo.id === id)?.resumo.identificacao ?? `equipamento ${id}`;

  /** O PDF da inspeção da fila e o compartilhar do Android (F8-R06). */
  async function relatorio(f: NaFila) {
    try {
      const nome = `inspecao-${f.nova.data}-${f.nova.equipamento_id}.pdf`;
      await compartilhar(await gerarPdf(nome, await montarRelatorio(f)));
    } catch (e) {
      toast.erro(textoDoErro(e));
    }
  }
</script>

<section class="space-y-3" data-fila>
  <h1 class="t-pagina font-semibold">Para enviar ao ERP</h1>
  {#if semComputador}
    <p class="t-cartao t-texto" data-aviso-sem-computador>O envio começa quando você parear com o Eng ERP. Até lá, tudo fica guardado no celular.</p>
    <button class="btn btn-primario min-h-12 w-full justify-center" onclick={() => ir({ nome: 'parear' })} data-ir-parear>Parear com o Eng ERP</button>
  {:else}
    <button class="btn btn-primario min-h-12 w-full justify-center" disabled={campo.sincronizando} onclick={sincronizarAgora} data-sincronizar>
      {campo.sincronizando ? 'Sincronizando…' : 'Sincronizar no Wi-Fi do escritório'}</button>
  {/if}
  {#each campo.fila as f (f.nova.uuid)}
    <div class="t-cartao space-y-2" data-na-fila={f.nova.equipamento_id}>
      <button class="block w-full text-left" onclick={() => ir({ nome: 'inspecao', uuid: f.nova.uuid })}>
        <span class="block font-medium">{nomeDe(f.nova.equipamento_id)} · {dataBr(f.nova.data)}</span>
        <span class="block t-legenda text-texto-3">{f.nova.itens.length} itens · {f.nova.itens.filter((i) => i.resposta === 'nao_conforme').length} não conformes</span>
      </button>
      {#if f.erro}<p class="t-legenda text-perigo">{f.erro}</p>{/if}
      <button class="btn min-h-11 w-full justify-center" onclick={() => relatorio(f)} data-relatorio>Relatório em PDF e compartilhar</button>
    </div>
  {/each}
  {#each campo.mudancas as m (m.uuid)}
    <div class="t-cartao space-y-1" data-mudanca-na-fila={m.mudanca.tipo}>
      <p class="font-medium">{descrever(m.mudanca, v)}</p>
      <p class="t-legenda {m.enviada ? 'text-texto-3' : 'text-alerta'}">{m.enviada ? 'No ERP, esperando a importação ("Vindos do celular")' : semComputador ? 'A enviar ao parear' : 'A enviar na sincronia'}</p>
      {#if m.erro}<p class="t-legenda text-perigo">{m.erro}</p>{/if}
    </div>
  {/each}
  {#if !campo.fila.length && !campo.mudancas.length}
    <p class="t-legenda text-texto-3">Nada esperando: tudo já está no ERP.</p>
  {/if}
</section>
