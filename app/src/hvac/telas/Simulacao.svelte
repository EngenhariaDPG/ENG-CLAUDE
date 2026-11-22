<!-- Tela Simulação: roda o projeto no EnergyPlus (vem com o instalador) e compara, zona a zona,
     o pico de resfriamento dele com o do cálculo do programa. À esquerda, o local e o arquivo
     climático; à direita, a tabela da comparação. -->
<script lang="ts">
  import type { ConfigSimulacao, SimulacaoComparada } from '../gerado/api';
  import { estado, alterar, copia } from '../estado.svelte';
  import { chamar, escolherArquivo, salvarComo } from '../api';
  import { tratarErro } from '$lib/canal';
  import { toast } from '$lib/toast.svelte';
  import { br } from '../formato';
  import CampoNumero from '../ui/CampoNumero.svelte';

  const cfg = $derived(estado.painel!.projeto.simulacao);
  let energyplus = $state<string | null>(null);
  let rodando = $state(false);
  let res = $state<SimulacaoComparada | null>(null);

  // onde está o EnergyPlus: o escolhido pelo usuário ou o que veio com o instalador
  chamar('hvac_energyplus').then((c) => (energyplus = c)).catch(tratarErro);

  function mudar(f: (c: ConfigSimulacao) => void) {
    const c = copia(cfg);
    f(c);
    alterar('hvac_definir_simulacao', { config: c });
  }

  async function escolherEnergyplus() {
    const caminho = await escolherArquivo('Onde está o energyplus.exe?', { nome: 'EnergyPlus', extensoes: ['exe'] });
    if (!caminho) return;
    try {
      energyplus = await chamar('hvac_definir_energyplus', { caminho });
    } catch (e) {
      tratarErro(e);
    }
  }

  async function escolherEpw() {
    const caminho = await escolherArquivo('Arquivo climático', { nome: 'Clima EnergyPlus', extensoes: ['epw'] });
    if (caminho) mudar((c) => (c.epw = caminho));
  }

  async function gravarIdf() {
    const nome = `${estado.painel!.projeto.obra.obra || 'projeto'}.idf`;
    const caminho = await salvarComo('Salvar IDF', nome, { nome: 'Modelo EnergyPlus', extensoes: ['idf'] });
    if (!caminho) return;
    try {
      await chamar('hvac_gerar_idf', { caminho });
      toast.ok('IDF salvo');
    } catch (e) {
      tratarErro(e);
    }
  }

  async function simular() {
    rodando = true;
    try {
      res = await chamar('hvac_simular');
    } catch (e) {
      tratarErro(e);
    } finally {
      rodando = false;
    }
  }

  /** Cor da diferença: até 15% é normal entre os métodos; acima, vale conferir o ambiente. */
  const cor = (d: number) => (Math.abs(d) <= 15 ? 'text-texto' : Math.abs(d) <= 30 ? 'text-alerta' : 'text-perigo');
</script>

<div class="flex h-full">
  <aside class="flex w-96 shrink-0 flex-col gap-4 overflow-y-auto border-r border-borda bg-superficie p-4">
    <div>
      <span class="rotulo">EnergyPlus desta máquina</span>
      <p class="t-legenda break-all {energyplus ? 'text-texto-2' : 'text-alerta'}">{energyplus ?? 'Não achado. Ele vem com o instalador do Eng HVAC: reinstale, ou aponte outro energyplus.exe.'}</p>
      <button class="btn btn-sm mt-1" onclick={escolherEnergyplus}>Usar outro energyplus.exe</button>
    </div>
    <div class="grid grid-cols-3 gap-3">
      <label><span class="rotulo">Longitude (°)</span><CampoNumero valor={cfg.longitude_graus} casas={2} aoMudar={(v) => v !== null && mudar((c) => (c.longitude_graus = v))} /></label>
      <label><span class="rotulo">Fuso (h)</span><CampoNumero valor={cfg.fuso_h} casas={1} aoMudar={(v) => v !== null && mudar((c) => (c.fuso_h = v))} /></label>
      <label><span class="rotulo">Altitude (m)</span><CampoNumero valor={cfg.altitude_m} casas={0} aoMudar={(v) => v !== null && mudar((c) => (c.altitude_m = v))} /></label>
    </div>
    <p class="t-legenda text-texto-3">A latitude e o mês vêm dos parâmetros do RTS (tela Projeto); as temperaturas, das condições de projeto.</p>
    <div>
      <span class="rotulo">Arquivo climático (.epw), para a energia do ano</span>
      <p class="t-legenda break-all text-texto-2">{cfg.epw || 'Nenhum: só o dia de projeto.'}</p>
      <div class="mt-1 flex gap-2">
        <button class="btn btn-sm" onclick={escolherEpw}>Escolher .epw</button>
        {#if cfg.epw}<button class="btn btn-sm btn-fantasma" onclick={() => mudar((c) => (c.epw = ''))}>Tirar</button>{/if}
      </div>
    </div>
    <div class="flex gap-2">
      <button class="btn btn-primario" disabled={!energyplus || rodando} onclick={simular}>{rodando ? 'Simulando…' : 'Simular'}</button>
      <button class="btn" onclick={gravarIdf}>Salvar IDF</button>
    </div>
    <p class="t-legenda text-texto-3">
      O modelo é simplificado: paredes sem massa térmica (só o U), sistema ideal, vizinhos não condicionados à temperatura interna + ΔT do
      ambiente. Serve para conferir a ordem de grandeza e o horário do pico, não substitui o cálculo.
    </p>
  </aside>

  <div class="min-w-0 flex-1 overflow-auto p-4">
    {#if !res}
      <p class="t-texto text-texto-3">Clique em “Simular” para comparar o cálculo com o EnergyPlus.</p>
    {:else}
      <table class="tabela w-full">
        <thead>
          <tr><th>Ambiente</th><th class="text-right">Programa (kcal/h)</th><th class="text-right">Hora</th><th class="text-right">EnergyPlus (kcal/h)</th><th class="text-right">Hora</th><th class="text-right">Diferença</th>{#if res.comparacao.some((c) => c.zona.anual_kwh !== null)}<th class="text-right">Ano (kWh térmicos)</th>{/if}</tr>
        </thead>
        <tbody>
          {#each res.comparacao as c}
            <tr>
              <td>{c.zona.zona}</td>
              <td class="text-right">{br(c.programa_kcal_h, 0)}</td>
              <td class="text-right">{c.programa_hora} h</td>
              <td class="text-right">{br(c.zona.pico_kcal_h, 0)}</td>
              <td class="text-right">{c.zona.hora} h</td>
              <td class="text-right {cor(c.diferenca_pct)}">{c.diferenca_pct > 0 ? '+' : ''}{br(c.diferenca_pct, 1)}%</td>
              {#if c.zona.anual_kwh !== null}<td class="text-right">{br(c.zona.anual_kwh, 0)}</td>{/if}
            </tr>
          {/each}
        </tbody>
      </table>
      <p class="mt-3 t-legenda text-texto-3">
        {res.resultado.avisos} avisos do EnergyPlus{res.resultado.severos.length ? `, ${res.resultado.severos.length} graves` : ''}. Arquivos (relatório eplustbl.htm incluso) em {res.resultado.pasta}.
      </p>
      {#each res.resultado.severos as s}<p class="t-legenda text-perigo">{s}</p>{/each}
      {#each res.resultado.simplificacoes as s}<p class="t-legenda text-texto-3">• {s}</p>{/each}
    {/if}
  </div>
</div>
