<script lang="ts">
  // O gráfico de Gantt do cronograma (1.2), em SVG, linha a linha com a tabela ao lado (a mesma altura
  // de linha). Desenha: a régua (meses e dias ou semanas), os fins de semana (calendário de dias
  // úteis), a linha de hoje e a da entrega combinada, as barras (azul; vermelha no caminho crítico;
  // contorno vermelho quando atrasada) com o % feito por dentro, o grupo como colchete, o marco como
  // losango, a linha de base cinza embaixo e as setas das dependências. Clicar escolhe a linha.
  import type { Calculo, Etapa } from '../../gerado/api';

  let {
    etapas,
    calculo,
    zoom = 'dia',
    mostrarBase = true,
    uteis = true,
    entrega = null,
    selecionada = $bindable(-1),
    linha = 32,
    cabecalho = 44,
  }: {
    etapas: Etapa[];
    calculo: Calculo | null;
    zoom?: 'dia' | 'semana' | 'mes';
    mostrarBase?: boolean;
    uteis?: boolean;
    entrega?: string | null;
    selecionada?: number;
    linha?: number;
    cabecalho?: number;
  } = $props();

  const DIA = 86_400_000;
  const MESES = ['jan', 'fev', 'mar', 'abr', 'mai', 'jun', 'jul', 'ago', 'set', 'out', 'nov', 'dez'];
  /** "2026-11-16" → dia (UTC, sem fuso). */
  const d = (s: string) => Date.parse(`${s}T00:00:00Z`);
  const px = $derived(zoom === 'dia' ? 26 : zoom === 'semana' ? 12 : 4);
  const calc = $derived(calculo?.etapas ?? []);

  // a janela: do primeiro começo (ou da linha de base) até o último fim, com folga dos dois lados
  const janela = $derived.by(() => {
    const datas: number[] = [];
    calc.forEach((c) => datas.push(d(c.inicio), d(c.fim)));
    etapas.forEach((e) => { if (e.base_inicio) datas.push(d(e.base_inicio)); if (e.base_fim) datas.push(d(e.base_fim)); });
    if (entrega) datas.push(d(entrega));
    const hoje = Date.UTC(new Date().getFullYear(), new Date().getMonth(), new Date().getDate());
    if (!datas.length) datas.push(hoje);
    const ini = Math.min(...datas) - (zoom === 'mes' ? 15 : 3) * DIA;
    const fim = Math.max(...datas) + (zoom === 'mes' ? 45 : 10) * DIA;
    return { ini, dias: Math.round((fim - ini) / DIA), hoje };
  });
  const largura = $derived(janela.dias * px);
  const altura = $derived(cabecalho + Math.max(etapas.length, 1) * linha);
  /** A posição x do começo do dia. */
  const x = (s: string | number) => ((typeof s === 'string' ? d(s) : s) - janela.ini) / DIA * px;
  const yMeio = (i: number) => cabecalho + i * linha + linha / 2;

  /** Os dias da janela: posição, dia do mês, mês e se é fim de semana. */
  const dias = $derived(
    Array.from({ length: janela.dias }, (_, k) => {
      const t = new Date(janela.ini + k * DIA);
      return { k, dia: t.getUTCDate(), mes: t.getUTCMonth(), ano: t.getUTCFullYear(), semana: t.getUTCDay() };
    }),
  );
  const meses = $derived(dias.filter((x) => x.dia === 1 || x.k === 0));
  const grupo = $derived(etapas.map((e, i) => (etapas[i + 1]?.nivel ?? -1) > e.nivel));
  const pos = $derived(new Map(etapas.map((e, i) => [e.id, i])));

  /** As setas: de onde sai (fim ou começo da outra) até onde chega (começo ou fim desta). */
  const setas = $derived.by(() => {
    const l: string[] = [];
    etapas.forEach((e, s) => {
      for (const dep of e.depende_de) {
        const p = pos.get(dep.etapa);
        const cp = p !== undefined ? calc[p] : undefined;
        const cs = calc[s];
        if (p === undefined || !cp || !cs) continue;
        const marcoP = etapas[p].duracao === 0;
        const x1 = dep.tipo === 'ii' ? x(cp.inicio) : x(cp.fim) + (marcoP ? px / 2 : px);
        const x2 = dep.tipo === 'tt' ? x(cs.fim) + px : x(cs.inicio);
        const y1 = yMeio(p);
        const y2 = yMeio(s);
        const sai = dep.tipo === 'ii' ? x1 - 8 : x1 + 8;
        // desce no meio entre as linhas quando a chegada fica para trás da saída
        if ((dep.tipo !== 'tt' && x2 < sai + 4) || dep.tipo === 'tt') {
          const ym = y2 - (y2 > y1 ? linha / 2 : -linha / 2);
          const fimX = dep.tipo === 'tt' ? x2 + 8 : x2 - 8;
          l.push(`M${x1},${y1} H${sai} V${ym} H${fimX} V${y2} H${x2 + (dep.tipo === 'tt' ? 2 : -2)}`);
        } else l.push(`M${x1},${y1} H${sai} V${y2} H${x2 - 2}`);
      }
    });
    return l;
  });
</script>

<svg width={largura} height={altura} class="block select-none" role="img" aria-label="Gráfico de Gantt do cronograma">
  <defs>
    <marker id="gantt-seta" viewBox="0 0 6 6" refX="5" refY="3" markerWidth="6" markerHeight="6" orient="auto-start-reverse">
      <path d="M0,0 L6,3 L0,6 z" fill="var(--texto-2)" />
    </marker>
  </defs>
  <!-- fins de semana e a régua -->
  {#each dias as t (t.k)}
    {#if uteis && (t.semana === 0 || t.semana === 6) && zoom !== 'mes'}
      <rect x={t.k * px} y={cabecalho} width={px} height={altura - cabecalho} fill="var(--superficie-2)" />
    {/if}
    {#if zoom === 'dia'}
      <text x={t.k * px + px / 2} y={cabecalho - 8} text-anchor="middle" font-size="10" fill={t.semana === 0 || t.semana === 6 ? 'var(--texto-3)' : 'var(--texto-2)'}>{t.dia}</text>
    {:else if zoom === 'semana' && t.semana === 1}
      <line x1={t.k * px} x2={t.k * px} y1={cabecalho - 18} y2={altura} stroke="var(--borda)" />
      <text x={t.k * px + 3} y={cabecalho - 8} font-size="10" fill="var(--texto-2)">{t.dia}/{t.mes + 1}</text>
    {/if}
  {/each}
  {#each meses as m (m.k)}
    <line x1={m.k * px} x2={m.k * px} y1="0" y2={altura} stroke="var(--borda-forte)" />
    <text x={m.k * px + 4} y="14" font-size="11" font-weight="600" fill="var(--texto)">{MESES[m.mes]} {m.ano}</text>
  {/each}
  <line x1="0" x2={largura} y1={cabecalho - 0.5} y2={cabecalho - 0.5} stroke="var(--borda-forte)" />
  <!-- as linhas da tabela (a escolhida em destaque) -->
  {#each etapas as _, i (i)}
    <rect x="0" y={cabecalho + i * linha} width={largura} height={linha} fill={i === selecionada ? 'var(--acento-suave)' : 'transparent'}
      role="button" tabindex="-1" aria-label="linha {i + 1}" onclick={() => (selecionada = i)} onkeydown={() => {}} />
    <line x1="0" x2={largura} y1={cabecalho + (i + 1) * linha - 0.5} y2={cabecalho + (i + 1) * linha - 0.5} stroke="var(--borda)" stroke-opacity="0.5" />
  {/each}
  <!-- hoje e a entrega combinada -->
  <line x1={x(janela.hoje)} x2={x(janela.hoje)} y1={cabecalho - 18} y2={altura} stroke="var(--acento)" stroke-width="1.5" />
  <text x={x(janela.hoje) + 3} y={cabecalho - 22} font-size="10" fill="var(--acento)">hoje</text>
  {#if entrega}
    <line x1={x(entrega) + px} x2={x(entrega) + px} y1={cabecalho - 18} y2={altura} stroke="var(--perigo)" stroke-dasharray="4 3" />
    <text x={x(entrega) + px - 3} y={cabecalho - 22} font-size="10" text-anchor="end" fill="var(--perigo)">entrega</text>
  {/if}
  <!-- as setas das dependências -->
  {#each setas as caminho, k (k)}
    <path d={caminho} fill="none" stroke="var(--texto-2)" stroke-width="1" marker-end="url(#gantt-seta)" />
  {/each}
  <!-- as barras -->
  {#each etapas as e, i (e.id)}
    {@const c = calc[i]}
    {#if c}
      {@const y = cabecalho + i * linha}
      {@const x1 = x(c.inicio)}
      {@const x2 = x(c.fim) + px}
      {#if mostrarBase && e.base_inicio && e.base_fim}
        <rect x={x(e.base_inicio)} y={y + linha - 9} width={Math.max(x(e.base_fim) + px - x(e.base_inicio), 3)} height="3" fill="var(--texto-3)" opacity="0.6" />
      {/if}
      {#if grupo[i]}
        <path d="M{x1},{y + 10} H{x2} V{y + 20} L{x2 - 5},{y + 15} H{x1 + 5} L{x1},{y + 20} Z" fill="var(--texto)" opacity="0.85" />
      {:else if e.duracao === 0 && !e.concluida_em}
        {@const cx = x(c.fim) + px / 2}
        <path d="M{cx},{y + 8} L{cx + 8},{y + 16} L{cx},{y + 24} L{cx - 8},{y + 16} Z" fill={c.critica ? 'var(--perigo)' : 'var(--texto)'} />
        <text x={cx + 12} y={y + 20} font-size="10" fill="var(--texto-2)">{c.fim.slice(8, 10)}/{c.fim.slice(5, 7)}</text>
      {:else}
        <rect x={x1} y={y + 8} width={Math.max(x2 - x1, 3)} height="16" rx="2" fill={c.critica ? 'var(--perigo)' : 'var(--acento)'} opacity="0.35"
          stroke={c.atrasada ? 'var(--perigo)' : 'none'} stroke-width="1.5" role="button" tabindex="-1" aria-label={e.nome} onclick={() => (selecionada = i)} onkeydown={() => {}} />
        <rect x={x1} y={y + 8} width={Math.max((x2 - x1) * c.percentual / 100, 0)} height="16" rx="2" fill={c.critica ? 'var(--perigo)' : 'var(--acento)'} pointer-events="none" />
        {#if e.responsavel || c.percentual}
          <text x={x2 + 4} y={y + 20} font-size="10" fill="var(--texto-2)" pointer-events="none">{c.percentual ? `${c.percentual}%` : ''}{e.responsavel ? ` ${e.responsavel}` : ''}</text>
        {/if}
      {/if}
    {/if}
  {/each}
</svg>
