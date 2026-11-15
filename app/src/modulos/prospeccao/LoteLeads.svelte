<script lang="ts">
  // A barra do trabalho em lote: a mesma ação para os leads selecionados ou, sem seleção, para
  // todos os que casam com o filtro da tela. Toda ação pede confirmação com o número de leads.
  import { executar, noDesktop } from '$lib/api';
  import { toast } from '$lib/toast.svelte';
  import { CANAIS, RESULTADOS_CONTATO, entradas, inteiro } from '$lib/formato';
  import type { AcaoLote, Canal, FiltroLead, ResultadoDoLote } from '$lib/tipos';
  import Campo from '$lib/ui/Campo.svelte';
  import Confirmar from '$lib/ui/Confirmar.svelte';
  import FormModal from '$lib/kit/FormModal.svelte';
  import { Formulario } from '$lib/kit/formulario.svelte';

  let {
    campanhaId,
    filtro,
    total,
    ids = $bindable(),
    onfeito,
    onvalidar,
  }: {
    campanhaId: number;
    /** o filtro da tela (sem página) */
    filtro: FiltroLead;
    /** leads no filtro */
    total: number;
    /** a seleção */
    ids: number[];
    onfeito: () => void;
    onvalidar: () => void;
  } = $props();

  const n = $derived(ids.length ? ids.length : total);
  const alvo = $derived<FiltroLead>(ids.length ? { ...filtro, ids } : { ...filtro, ids: null });
  const escopo = $derived(ids.length ? `${inteiro(ids.length)} selecionado(s)` : `todos os ${inteiro(total)} deste filtro`);

  const ROTULOS: Record<AcaoLote, string> = {
    repesquisar: 'Pesquisar de novo',
    gerar_mensagens: 'Gerar mensagens',
    aprovar: 'Aprovar mensagens',
    priorizar: 'Passar na frente da fila',
    tirar_prioridade: 'Tirar da frente da fila',
    descartar: 'Descartar',
    registrar_contato: 'Registrar contato',
  };
  const EXPLICA: Partial<Record<AcaoLote, string>> = {
    repesquisar: 'Voltam para a fila e a pesquisa (site, busca, Raio-X) é feita de novo, na frente dos outros. Aprovados e contatados ficam como estão.',
    gerar_mensagens: 'A fila escreve (ou reescreve) as mensagens dos que já foram pesquisados, mesmo abaixo da nota mínima.',
    aprovar: 'As mensagens prontas ficam aprovadas; os outros ficam de fora.',
    priorizar: 'Os que ainda estão na fila passam na frente.',
    tirar_prioridade: 'Voltam para a ordem normal da fila.',
  };

  let confirmar = $state(false);
  let acao = $state<AcaoLote>('repesquisar');
  function pedir(a: AcaoLote) {
    acao = a;
    if (a === 'descartar') {
      desc = { motivo: '', nao_contatar: false };
      abrirDescarte = true;
    } else if (a === 'registrar_contato') {
      ct = { canal: 'whatsapp', resultado: 'enviado', descricao: '' };
      abrirContato = true;
    } else confirmar = true;
  }

  function contar(r: ResultadoDoLote): string {
    const fora = r.pulados.map((p) => `${inteiro(p.n)} ${p.motivo}`).join('; ');
    return `${r.acao}: ${inteiro(r.feitos)} de ${inteiro(r.total)}${fora ? ` · de fora: ${fora}` : ''}`;
  }
  async function rodar(dados: { acao: AcaoLote; motivo?: string | null; nao_contatar?: boolean | null; contato?: object | null }) {
    const r = await executar('campanha_lote', { id: campanhaId, filtro: alvo, dados: dados as never });
    if (r) {
      if (r.feitos) toast.ok(contar(r));
      else toast.erro(contar(r));
      ids = [];
      onfeito();
    }
  }

  let abrirDescarte = $state(false);
  let desc = $state({ motivo: '', nao_contatar: false });
  const formDescarte = new Formulario(async () => {
    abrirDescarte = false;
    await rodar({ acao: 'descartar', motivo: desc.motivo || null, nao_contatar: desc.nao_contatar });
  });

  let abrirContato = $state(false);
  let ct = $state({ canal: 'whatsapp' as Canal, resultado: 'enviado', descricao: '' });
  const formContato = new Formulario(async () => {
    abrirContato = false;
    await rodar({ acao: 'registrar_contato', contato: { canal: ct.canal, resultado: ct.resultado, descricao: ct.descricao || null, retornar_em: null } });
  });

  async function validar() {
    const r = await executar('campanha_validar', { id: campanhaId, filtro: alvo });
    if (r) onvalidar();
  }
  async function exportar() {
    const r = await executar('campanha_exportar', { id: campanhaId, filtro: alvo });
    if (r) {
      toast.ok(`${inteiro(r.linhas)} lead(s) exportado(s) para ${r.arquivo}`);
      if (noDesktop) executar('sistema_abrir_pasta', { caminho: r.arquivo });
    }
  }
</script>

<div class="flex flex-wrap items-center gap-1.5 border-b border-borda bg-superficie-2 px-3 py-2 text-[12px]">
  <span class="mr-1">Para <b>{escopo}</b>:</span>
  <button class="btn btn-sm" disabled={!n} onclick={() => pedir('repesquisar')}>Pesquisar de novo</button>
  <button class="btn btn-sm" disabled={!n} onclick={() => pedir('gerar_mensagens')}>Gerar mensagens</button>
  <button class="btn btn-sm" disabled={!n} onclick={() => pedir('aprovar')}>Aprovar</button>
  <button class="btn btn-sm" disabled={!n} onclick={validar} title="Confere telefones, e-mails e site destes leads em segundo plano">Validar contatos</button>
  <button class="btn btn-sm" disabled={!n} onclick={() => pedir('priorizar')}>Na frente da fila</button>
  <button class="btn btn-sm" disabled={!n} onclick={() => pedir('registrar_contato')}>Registrar contato…</button>
  <button class="btn btn-sm" disabled={!n} onclick={() => pedir('descartar')}>Descartar…</button>
  <button class="btn btn-sm btn-fantasma" disabled={!n} onclick={exportar} title="Planilha (CSV) na pasta Exportações dos arquivos do Eng">Exportar</button>
  {#if ids.length}
    <button class="link ml-auto" onclick={() => (ids = [])}>Limpar seleção</button>
  {/if}
</div>

<Confirmar bind:aberto={confirmar} titulo={`${ROTULOS[acao]}: ${inteiro(n)} lead(s)?`} texto={EXPLICA[acao] ?? ''} rotulo={ROTULOS[acao]} onconfirmar={() => rodar({ acao })} />

<FormModal bind:aberto={abrirDescarte} titulo={`Descartar ${inteiro(n)} lead(s)`} largura="max-w-md" form={formDescarte} rotulo="Descartar" tom="perigo" classe="">
  <Campo rotulo="Motivo (fica na linha do tempo de cada um)"><input class="input" bind:value={desc.motivo} placeholder="ex.: fora do perfil" /></Campo>
  <label class="mt-2 flex items-center gap-2 text-[13px]"><input type="checkbox" bind:checked={desc.nao_contatar} /> Pôr também na lista de não contatar</label>
</FormModal>

<FormModal bind:aberto={abrirContato} titulo={`Registrar contato em ${inteiro(n)} lead(s)`} largura="max-w-md" form={formContato} rotulo="Registrar" classe="">
  <div class="grid gap-3">
    <Campo rotulo="Canal">
      <select class="input" bind:value={ct.canal}>{#each entradas(CANAIS) as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
    </Campo>
    <Campo rotulo="Resultado">
      <select class="input" bind:value={ct.resultado}>{#each entradas(RESULTADOS_CONTATO).filter(([k]) => k !== 'retornar' && k !== 'interessado') as [k, v] (k)}<option value={k}>{v}</option>{/each}</select>
    </Campo>
    <Campo rotulo="O que aconteceu (opcional)"><input class="input" bind:value={ct.descricao} /></Campo>
    <p class="text-[11px] text-texto-3">Interesse e retorno combinado são de um a um (viram tarefa na agenda): registre na ficha do lead.</p>
  </div>
</FormModal>
