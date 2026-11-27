<script lang="ts">
  // "Vindos do celular" (fase 8, F8-R13): o que o Eng Campo criou ou mudou na rua, sem o computador (obra,
  // equipamento e cliente novos, idas para obra, saídas, correções, arquivos e as inspeções que dependem
  // deles). Nada muda nas fichas antes de o RT aceitar aqui.
  //
  // Em cada coisa nova: "Criar novo" ou "É o mesmo que" uma ficha parecida que o ERP já tem (o ERP mostra
  // as parecidas pelo nome ou pelo número de série). "Recusar" arquiva junto o que depende dela. "Aceitar
  // tudo" aceita na ordem certa e mostra o que ficou esperando, com o motivo.
  import { onMount } from 'svelte';
  import { chamar, tratarErro } from '../api';
  import type { ResumoMudanca } from '../gerado/api';
  import { data as dataBr } from '$lib/formato';
  import { ir } from '$lib/rota.svelte';
  import { toast } from '$lib/toast.svelte';
  import Badge from '$lib/ui/Badge.svelte';
  import Carregando from '$lib/ui/Carregando.svelte';
  import MoldeLista from '$lib/ui/lista/MoldeLista.svelte';
  import Vazio from '$lib/ui/Vazio.svelte';

  let lista = $state<ResumoMudanca[] | null>(null);
  let busca = $state('');
  let todas = $state(false);
  let ocupado = $state(false);
  /** A escolha de cada coisa nova: '' = criar nova; senão o id da ficha que já existe. */
  let escolha = $state<Record<number, string>>({});
  /** O que o último "Aceitar tudo" não conseguiu aceitar (id → motivo). */
  let falhas = $state<Record<number, string>>({});

  async function carregar() {
    try {
      lista = await chamar('campo_mudancas_listar', { todas });
    } catch (e) {
      tratarErro(e);
    }
  }
  onMount(carregar);

  const visiveis = $derived(
    (lista ?? []).filter((m) => !busca.trim() || `${m.descricao} ${m.onde ?? ''}`.toLowerCase().includes(busca.trim().toLowerCase())),
  );
  const esperando = $derived((lista ?? []).filter((m) => m.situacao === 'espera').length);
  const descricaoDe = (id: number) => lista?.find((m) => m.id === id)?.descricao ?? `mudança ${id}`;
  const nova = (m: ResumoMudanca) => ['cliente_novo', 'obra_nova', 'equipamento_novo'].includes(m.mudanca.tipo);

  /** Para onde a linha leva depois de aceita (a ficha gravada). */
  function destino(m: ResumoMudanca): string | null {
    if (m.resultado_id == null) return null;
    const t = m.mudanca.tipo;
    if (t === 'cliente_novo') return `/clientes/${m.resultado_id}`;
    if (t === 'obra_nova' || t === 'obra_editada') return `/obras/${m.resultado_id}`;
    if (t === 'arquivo') return `/documentos/${m.resultado_id}`;
    if (t === 'inspecao') return null;
    return `/equipamentos/${m.resultado_id}`;
  }

  async function aceitar(m: ResumoMudanca) {
    ocupado = true;
    try {
      const mesmo = escolha[m.id] ? Number(escolha[m.id]) : null;
      await chamar('campo_mudanca_aceitar', { id: m.id, mesmo_que: mesmo });
      toast.ok(`Aceita: ${m.descricao}`);
      delete falhas[m.id];
      await carregar();
    } catch (e) {
      tratarErro(e);
    } finally {
      ocupado = false;
    }
  }

  async function recusar(m: ResumoMudanca) {
    ocupado = true;
    try {
      const n = await chamar('campo_mudanca_recusar', { id: m.id });
      toast.ok(n > 1 ? `Recusadas ${n}: esta e as que dependiam dela` : 'Recusada');
      await carregar();
    } catch (e) {
      tratarErro(e);
    } finally {
      ocupado = false;
    }
  }

  async function aceitarTudo() {
    ocupado = true;
    try {
      const r = await chamar('campo_mudancas_aceitar_tudo', {});
      falhas = Object.fromEntries(r.falharam.map((f) => [f.id, f.erro]));
      if (r.falharam.length) toast.erro(`Aceitas ${r.aceitas}; ${r.falharam.length} ficaram esperando (veja o motivo na linha)`);
      else toast.ok(`Aceitas ${r.aceitas}`);
      await carregar();
    } catch (e) {
      tratarErro(e);
    } finally {
      ocupado = false;
    }
  }

  const SITUACAO: Record<string, [string, 'amarelo' | 'verde' | 'cinza']> = {
    espera: ['espera', 'amarelo'],
    aceita: ['aceita', 'verde'],
    recusada: ['recusada', 'cinza'],
  };
</script>

<MoldeLista titulo="Vindos do celular"
  explicacao="O que o Eng Campo criou ou mudou na rua. Nada muda nas fichas antes de você aceitar. Em cada coisa nova, escolha criar ou dizer que é a mesma de uma ficha que já existe."
  bind:busca dicaBusca="Buscar pela descrição, equipamento ou obra">
  {#snippet filtros()}
    <label class="flex items-center gap-2 t-legenda text-texto-2"><input type="checkbox" bind:checked={todas} onchange={carregar} /> Ver as já aceitas e recusadas</label>
  {/snippet}
  {#snippet acao()}<button class="btn btn-primario" disabled={!esperando || ocupado} onclick={aceitarTudo} data-aceitar-tudo>Aceitar tudo{esperando ? ` (${esperando})` : ''}</button>{/snippet}
  {#if !lista}
    <Carregando />
  {:else if !visiveis.length}
    <Vazio titulo={busca ? 'Nada encontrado' : 'Nada esperando'} texto={busca ? '' : 'O que o Eng Campo criar ou mudar sem o computador aparece aqui depois da sincronia no Wi-Fi do escritório.'} />
  {:else}
    <div class="overflow-x-auto">
      <table class="tabela" data-vindos>
        <thead><tr><th>Mudança</th><th>Feita em</th><th>Situação</th><th></th></tr></thead>
        <tbody>
          {#each visiveis as m (m.id)}
            <tr data-mudanca={m.mudanca.tipo}>
              <td>
                <div class="font-medium">{m.descricao}</div>
                {#if m.onde}<div class="t-legenda text-texto-2">{m.onde}</div>{/if}
                {#if m.espera_por.length}
                  <div class="t-legenda text-alerta">Depois de: {m.espera_por.map(descricaoDe).join('; ')}</div>
                {/if}
                {#if falhas[m.id]}<div class="t-legenda text-perigo">{falhas[m.id]}</div>{/if}
                {#if m.situacao === 'espera' && nova(m)}
                  <label class="mt-1 flex flex-wrap items-center gap-2 t-legenda">
                    <span class="text-texto-2">Ao aceitar:</span>
                    <select class="campo py-1" bind:value={escolha[m.id]} data-escolha>
                      <option value="">Criar novo</option>
                      {#each m.parecidas as p (p.id)}<option value={String(p.id)}>É o mesmo que: {p.nome}{p.detalhe ? ` · ${p.detalhe}` : ''}</option>{/each}
                    </select>
                    {#if !m.parecidas.length}<span class="text-texto-3">nenhuma ficha parecida no ERP</span>{/if}
                  </label>
                {/if}
              </td>
              <td class="t-legenda whitespace-nowrap">{dataBr(m.feita_em.slice(0, 10))}</td>
              <td><Badge texto={SITUACAO[m.situacao]?.[0] ?? m.situacao} tom={SITUACAO[m.situacao]?.[1] ?? 'cinza'} /></td>
              <td class="whitespace-nowrap text-right">
                {#if m.situacao === 'espera'}
                  <button class="btn btn-sm" disabled={ocupado || m.espera_por.length > 0} onclick={() => aceitar(m)} data-aceitar>Aceitar</button>
                  <button class="btn btn-sm" disabled={ocupado} onclick={() => recusar(m)} data-recusar>Recusar</button>
                {:else if destino(m)}
                  <button class="btn btn-sm" onclick={() => ir(destino(m)!)}>Abrir</button>
                {/if}
              </td>
            </tr>
          {/each}
        </tbody>
      </table>
    </div>
  {/if}
</MoldeLista>
