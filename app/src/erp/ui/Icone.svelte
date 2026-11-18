<script lang="ts">
  // Ícones do Eng ERP (ADR 0040: o mesmo estilo do Comercial, com ícones próprios). Traço mais fino e
  // pontas arredondadas, desenhados aqui (24×24) para não depender de biblioteca. O menu do topo
  // recebe este componente (`MenuSuperior icones={Icone}`), então precisa ter `seta-baixo`.
  let { nome, tamanho = 16 }: { nome: string; tamanho?: number } = $props();
  const P: Record<string, string> = {
    inicio: 'M4 11.5 12 5l8 6.5V20a1 1 0 0 1-1 1h-4.5v-6h-5v6H5a1 1 0 0 1-1-1z',
    empresa: 'M4 21V6.5L12 3l8 3.5V21M4 21h16M9 21v-5h6v5M8 9.5h2m4 0h2M8 13h2m4 0h2',
    clientes: 'M9 11a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7zM2.5 20a6.5 6.5 0 0 1 13 0M16 4.5a3.5 3.5 0 0 1 0 6.5M18 14.5a6.5 6.5 0 0 1 3.5 5.5',
    catalogo: 'M5 4h14v16H5zM9 8h6M9 12h6M9 16h3',
    orcamento: 'M6 3h9l4 4v14H6zM15 3v4h4M9 11h7M9 14h7M9 17h4',
    contrato: 'M6 3h9l4 4v14H6zM15 3v4h4M9 12h6M9 15.5l1.5 1.5 3-3',
    os: 'M9 4h6v3H9zM6 5.5H4.5V21h15V5.5H18M8 12h8M8 16h5',
    financeiro: 'M3 7h18v12H3zM3 11h18M7 15h3',
    ia: 'M12 3.5l1.8 4.7 4.7 1.8-4.7 1.8L12 16.5l-1.8-4.7-4.7-1.8 4.7-1.8zM18.5 15.5l.7 1.8 1.8.7-1.8.7-.7 1.8-.7-1.8-1.8-.7 1.8-.7z',
    backup: 'M12 3c4.4 0 8 1.3 8 3s-3.6 3-8 3-8-1.3-8-3 3.6-3 8-3zM4 6v12c0 1.7 3.6 3 8 3M20 6v5M17 15v6m-3-3 3 3 3-3',
    config: 'M12 15.2a3.2 3.2 0 1 0 0-6.4 3.2 3.2 0 0 0 0 6.4zM12 2.5v3M12 18.5v3M2.5 12h3M18.5 12h3M5.3 5.3l2.1 2.1M16.6 16.6l2.1 2.1M5.3 18.7l2.1-2.1M16.6 7.4l2.1-2.1',
    'seta-baixo': 'M6 9.5l6 6 6-6',
    check: 'M5 12.5l4.5 4.5L19 7.5',
    alerta: 'M12 4 2.8 19.5h18.4zM12 10v4.5M12 17.2v.3',
    sol: 'M12 16.5a4.5 4.5 0 1 0 0-9 4.5 4.5 0 0 0 0 9zM12 1.5v2.5m0 16v2.5M4.6 4.6l1.8 1.8m11.2 11.2 1.8 1.8M1.5 12H4m16 0h2.5M4.6 19.4l1.8-1.8M17.6 6.4l1.8-1.8',
    lua: 'M20.5 13.2A8.5 8.5 0 1 1 10.8 3.5a6.6 6.6 0 0 0 9.7 9.7z',
    pasta: 'M3 6.5h6l2 2h10V19H3z',
    // mapa: o alfinete de um lugar (o mapa dos clientes)
    mapa: 'M12 21s-6-5.5-6-10a6 6 0 1 1 12 0c0 4.5-6 10-6 10zM12 13a2 2 0 1 0 0-4 2 2 0 0 0 0 4z',
    // projeto: uma prancheta com as barras do cronograma
    projeto: 'M5 4h14v17H5zM9 2.5h6v3H9zM8 10h5M10 13.5h6M8 17h4',
    // documentos: duas folhas, a de trás aparecendo
    documentos: 'M8 3h8l4 4v12H8zM16 3v4h4M11 11h6M11 14.5h6M5 6.5V21h11',
    // sino (1.4): o que precisa de você; busca: a lupa do Ctrl+K
    sino: 'M18 8.5a6 6 0 0 0-12 0c0 6.5-3 8.5-3 8.5h18s-3-2-3-8.5M13.7 20.5a2 2 0 0 1-3.4 0',
    busca: 'M11 4a7 7 0 1 0 0 14 7 7 0 0 0 0-14zM20.5 20.5l-4.5-4.5',
    // ajuda: um círculo com o ponto de interrogação
    ajuda: 'M12 3a9 9 0 1 0 0 18a9 9 0 1 0 0-18zM9.5 9.5a2.5 2.5 0 1 1 3.5 2.3c-.6.3-1 .8-1 1.5v.7M12 16.5v.5',
  };
</script>

<svg width={tamanho} height={tamanho} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={P[nome] ?? P.inicio} />
</svg>
