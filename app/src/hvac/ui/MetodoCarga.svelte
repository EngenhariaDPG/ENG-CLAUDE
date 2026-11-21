<!-- Escolha do método de carga (Carrier ou RTS) e os parâmetros do RTS, com as séries em uso. -->
<script lang="ts">
  import type { MetodoCarga, ParametrosRts, PesoConstrucao } from '../gerado/api';
  import { estado, alterar, copia } from '../estado.svelte';
  import { br } from '../formato';
  import CampoNumero from './CampoNumero.svelte';

  const p = $derived(estado.painel!.projeto);
  const r = $derived(p.rts);

  function mudar(metodo: MetodoCarga, f?: (r: ParametrosRts) => void) {
    const c = copia(r);
    f?.(c);
    alterar('hvac_definir_metodo', { metodo, rts: c });
  }

  // séries de fábrica, iguais às do motor (`hvac-model/src/rts.rs`), só para mostrar
  function serieRts(peso: PesoConstrucao): number[] {
    const [f0, a] = peso === 'leve' ? [0.53, 0.5] : peso === 'media' ? [0.45, 0.65] : [0.35, 0.82];
    const resto = Array.from({ length: 23 }, (_, n) => a ** n);
    const s = resto.reduce((x, y) => x + y, 0);
    return [f0, ...resto.map((x) => ((1 - f0) * x) / s)];
  }
  function serieCts(peso: PesoConstrucao): number[] {
    const [k, tau] = peso === 'leve' ? [1, 1] : peso === 'media' ? [2, 2.5] : [3, 3.5];
    const v = Array.from({ length: 24 }, (_, n) => (n + 0.3) ** k * Math.exp(-n / tau));
    const s = v.reduce((x, y) => x + y, 0);
    return v.map((x) => x / s);
  }
  const rts = $derived(r.rts_nao_solar.length === 24 ? r.rts_nao_solar : serieRts(r.peso));
  const cts = $derived(r.cts_parede.length === 24 ? r.cts_parede : serieCts(r.peso));
  const series = $derived<[string, number[]][]>([['RTS não solar (24 h)', rts], ['CTS das paredes (24 h)', cts]]);
  const MESES = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez'];
</script>

<section class="card col-span-2">
  <div class="card-titulo">
    <span>Método de carga térmica</span>
    <select class="input h-7 w-64" value={p.metodo} onchange={(e) => mudar(e.currentTarget.value as MetodoCarga)}>
      <option value="carrier">Carrier (tabelas, como a planilha)</option>
      <option value="rts">RTS (ASHRAE, sol calculado)</option>
    </select>
  </div>
  {#if p.metodo === 'rts'}
    <div class="grid grid-cols-6 gap-3 p-4">
      <label><span class="rotulo">Latitude (°, sul negativo)</span><CampoNumero valor={r.latitude_graus} casas={2} min={-90} max={90} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.latitude_graus = v))} /></label>
      <label><span class="rotulo">Mês do dia de projeto</span>
        <select class="input" value={r.mes} onchange={(e) => mudar('rts', (c) => (c.mes = Number(e.currentTarget.value)))}>{#each MESES as m, i}<option value={i + 1}>{m}</option>{/each}</select>
      </label>
      <label><span class="rotulo">Amplitude diária (°C)</span><CampoNumero valor={r.amplitude_c} casas={1} min={0} max={30} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.amplitude_c = v))} /></label>
      <label><span class="rotulo">Construção</span>
        <select class="input" value={r.peso} onchange={(e) => mudar('rts', (c) => (c.peso = e.currentTarget.value as PesoConstrucao))}><option value="leve">leve</option><option value="media">média</option><option value="pesada">pesada</option></select>
      </label>
      <label><span class="rotulo">Fator solar do vidro (vazio = 0,87 × proteção)</span><CampoNumero valor={r.shgc} vazio min={0} max={1} aoMudar={(v) => mudar('rts', (c) => (c.shgc = v))} /></label>
      <label><span class="rotulo">Claridade do céu</span><CampoNumero valor={r.claridade} min={0.5} max={1.5} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.claridade = v))} /></label>
      <label><span class="rotulo">Absortância das paredes</span><CampoNumero valor={r.absortancia_parede} min={0} max={1} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.absortancia_parede = v))} /></label>
      <label><span class="rotulo">Absortância das coberturas</span><CampoNumero valor={r.absortancia_cobertura} min={0} max={1} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.absortancia_cobertura = v))} /></label>
      <label><span class="rotulo">Radiante: pessoas</span><CampoNumero valor={r.radiante_pessoas} min={0} max={1} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.radiante_pessoas = v))} /></label>
      <label><span class="rotulo">Radiante: iluminação</span><CampoNumero valor={r.radiante_iluminacao} min={0} max={1} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.radiante_iluminacao = v))} /></label>
      <label><span class="rotulo">Radiante: equipamentos</span><CampoNumero valor={r.radiante_equipamentos} min={0} max={1} aoMudar={(v) => v !== null && mudar('rts', (c) => (c.radiante_equipamentos = v))} /></label>
      <label class="flex items-end gap-2 pb-2 t-texto"><input type="checkbox" checked={r.conferido} onchange={(e) => mudar('rts', (c) => (c.conferido = e.currentTarget.checked))} /> Séries conferidas</label>
    </div>
    <div class="grid grid-cols-2 gap-4 px-4 pb-4">
      {#each series as [nome, serie]}
        <div>
          <span class="rotulo">{nome}</span>
          <div class="flex h-16 items-end gap-0.5">
            {#each serie as v, i}<span class="flex-1 bg-acento" style="height:{(v / Math.max(...serie)) * 100}%" title="hora {i}: {br(v * 100, 1)} %"></span>{/each}
          </div>
        </div>
      {/each}
    </div>
    <p class="px-4 pb-4 t-legenda text-texto-3">As séries de fábrica são geradas pelo programa (aproximação das tabelas da ASHRAE para construção leve, média e pesada). Confira antes de usar no projeto.</p>
  {/if}
</section>
