<script lang="ts">
  // Ícones de traço (24×24), desenhados aqui para não depender de biblioteca.
  let { nome, tamanho = 16 }: { nome: string; tamanho?: number } = $props();
  const P: Record<string, string> = {
    painel: 'M3 13h8V3H3zm10 8h8V11h-8zM3 21h8v-6H3zm10-18v6h8V3z',
    agenda: 'M4 5h16v16H4zM4 10h16M8 3v4m8-4v4M8 14l2 2 4-4',
    vendas: 'M3 20h18M6 16l4-5 3 3 5-7M15 7h3v3',
    empresas: 'M3 21V7l9-4 9 4v14M9 21v-6h6v6M7 10h2m6 0h2M7 14h2m6 0h2',
    funil: 'M3 4h18l-7 8v6l-4 2v-8z',
    propostas: 'M7 3h7l5 5v13H7zM14 3v5h5M10 13h6M10 17h6',
    projetos: 'M3 7h18v13H3zM8 7V4h8v3M3 12h18',
    os: 'M14.7 6.3a4 4 0 0 0-5.4 5.4L3 18v3h3l6.3-6.3a4 4 0 0 0 5.4-5.4l-2.6 2.6-2.8-2.8z',
    financeiro: 'M12 3v18M17 7H9.5a3.5 3.5 0 0 0 0 7h5a3.5 3.5 0 0 1 0 7H6',
    catalogo: 'M4 5h16M4 12h16M4 19h10',
    lista: 'M9 6h11M9 12h11M9 18h11M4 6h.01M4 12h.01M4 18h.01',
    raiox: 'M4 4h16v16H4zM8 8h8M8 12h8M8 16h5',
    contrato: 'M7 3h7l5 5v13H7zM14 3v5h5M10 12h6M10 16h4M9 20l2-2 2 2',
    config: 'M12 15a3 3 0 1 0 0-6 3 3 0 0 0 0 6zM19.4 15a1.7 1.7 0 0 0 .3 1.8l.1.1a2 2 0 1 1-2.8 2.8l-.1-.1a1.7 1.7 0 0 0-1.8-.3 1.7 1.7 0 0 0-1 1.5V21a2 2 0 1 1-4 0v-.1a1.7 1.7 0 0 0-1.1-1.5 1.7 1.7 0 0 0-1.8.3l-.1.1a2 2 0 1 1-2.8-2.8l.1-.1a1.7 1.7 0 0 0 .3-1.8 1.7 1.7 0 0 0-1.5-1H3a2 2 0 1 1 0-4h.1a1.7 1.7 0 0 0 1.5-1.1 1.7 1.7 0 0 0-.3-1.8l-.1-.1a2 2 0 1 1 2.8-2.8l.1.1a1.7 1.7 0 0 0 1.8.3H9a1.7 1.7 0 0 0 1-1.5V3a2 2 0 1 1 4 0v.1a1.7 1.7 0 0 0 1 1.5 1.7 1.7 0 0 0 1.8-.3l.1-.1a2 2 0 1 1 2.8 2.8l-.1.1a1.7 1.7 0 0 0-.3 1.8V9a1.7 1.7 0 0 0 1.5 1H21a2 2 0 1 1 0 4h-.1a1.7 1.7 0 0 0-1.5 1z',
    // sino (2.43, F4-R03): o que precisa de você, igual ao do ERP
    sino: 'M18 8.5a6 6 0 0 0-12 0c0 6.5-3 8.5-3 8.5h18s-3-2-3-8.5M13.7 20.5a2 2 0 0 1-3.4 0',
    busca: 'M11 19a8 8 0 1 0 0-16 8 8 0 0 0 0 16zm10 2-4.3-4.3',
    mais: 'M12 5v14M5 12h14',
    sol: 'M12 17a5 5 0 1 0 0-10 5 5 0 0 0 0 10zM12 1v2m0 18v2M4.2 4.2l1.4 1.4m12.8 12.8 1.4 1.4M1 12h2m18 0h2M4.2 19.8l1.4-1.4M18.4 5.6l1.4-1.4',
    lua: 'M21 12.8A9 9 0 1 1 11.2 3a7 7 0 0 0 9.8 9.8z',
    seta: 'M15 18l-6-6 6-6',
    'seta-baixo': 'M6 9l6 6 6-6',
    check: 'M20 6 9 17l-5-5',
    imprimir: 'M6 9V2h12v7M6 18H4a2 2 0 0 1-2-2v-5a2 2 0 0 1 2-2h16a2 2 0 0 1 2 2v5a2 2 0 0 1-2 2h-2M6 14h12v8H6z',
    lixo: 'M3 6h18M8 6V4h8v2M19 6l-1 14H6L5 6',
    editar: 'M12 20h9M16.5 3.5a2.1 2.1 0 0 1 3 3L7 19l-4 1 1-4z',
    telefone: 'M22 16.9v3a2 2 0 0 1-2.2 2 19.8 19.8 0 0 1-8.6-3.1 19.5 19.5 0 0 1-6-6A19.8 19.8 0 0 1 2.1 4.2 2 2 0 0 1 4.1 2h3a2 2 0 0 1 2 1.7c.1 1 .4 1.9.7 2.8a2 2 0 0 1-.5 2.1L8 9.9a16 16 0 0 0 6 6l1.3-1.3a2 2 0 0 1 2.1-.4c.9.3 1.8.6 2.8.7a2 2 0 0 1 1.7 2z',
    campanha: 'M3 11v2a1 1 0 0 0 1 1h2l5 4V6L6 10H4a1 1 0 0 0-1 1zM15.5 8.5a5 5 0 0 1 0 7M18.4 5.6a9 9 0 0 1 0 12.8',
    ia: 'M12 3l1.9 5.1L19 10l-5.1 1.9L12 17l-1.9-5.1L5 10l5.1-1.9zM19 15l.8 2.2L22 18l-2.2.8L19 21l-.8-2.2L16 18l2.2-.8z',
    base: 'M12 3c4.4 0 8 1.3 8 3s-3.6 3-8 3-8-1.3-8-3 3.6-3 8-3zM4 6v6c0 1.7 3.6 3 8 3s8-1.3 8-3V6M4 12v6c0 1.7 3.6 3 8 3s8-1.3 8-3v-6',
    whatsapp: 'M21 11.5a8.4 8.4 0 0 1-12.4 7.4L3 20.5l1.6-5.4A8.5 8.5 0 1 1 21 11.5zM9 9.5c.3 2 2.5 4.2 4.5 4.5l1.2-1.2 2 1-.4 1.5c-3.5.3-7.4-3.6-7.1-7.1l1.5-.4 1 2z',
    email: 'M4 5h16a1 1 0 0 1 1 1v12a1 1 0 0 1-1 1H4a1 1 0 0 1-1-1V6a1 1 0 0 1 1-1zm-1 1 9 7 9-7',
    mapa: 'M12 21s-7-5.5-7-11a7 7 0 0 1 14 0c0 5.5-7 11-7 11zm0-8.5a2.5 2.5 0 1 0 0-5 2.5 2.5 0 0 0 0 5z',
    externo: 'M14 4h6v6M20 4l-9 9M18 14v5a1 1 0 0 1-1 1H5a1 1 0 0 1-1-1V7a1 1 0 0 1 1-1h5',
    play: 'M7 4l13 8-13 8z',
    prumo: 'M12 2v5M9 7h6v4l-3 10-3-10zM9 11h6',
    enviar: 'M22 2 11 13M22 2l-7 20-4-9-9-4z',
    fechar: 'M18 6 6 18M6 6l12 12',
    pausa: 'M7 4h3v16H7zM14 4h3v16h-3z',
    copiar: 'M9 9h11v11H9zM5 15H4V4h11v1',
    recarregar: 'M20 11a8 8 0 1 0-2.3 5.7M20 4v7h-7',
    x: 'M18 6 6 18M6 6l12 12',
    documento: 'M21.4 11.1l-9.2 9.2a6 6 0 0 1-8.5-8.5l9.2-9.2a4 4 0 0 1 5.7 5.7l-9.2 9.2a2 2 0 0 1-2.8-2.8l8.5-8.5',
    visita: 'M3 21h18M5 21V8l7-5 7 5v13M9 21v-6h6v6',
    pasta: 'M3 6h7l2 2h9v11H3z',
    modelo: 'M5 3h9l5 5v13H5zM14 3v5h5M9 15h6M12 12v6',
    emitir: 'M5 21V3h9l5 5v13zM9 14l2 2 4-4',
    atividade: 'M4 5h16v11H8l-4 4zM8 9h8M8 12h5',
    // fluxo: gatilho → decisão → ação
    fluxo: 'M6 3a3 3 0 1 0 0 6 3 3 0 0 0 0-6zM12 9l3 3-3 3-3-3zM16 17h5v4h-5zM8 8l2.5 2.5M14 14l2.5 3',
    raio: 'M13 2 4 14h7l-1 8 9-12h-7z',
    // guindaste: torre, lança e gancho
    equipamento: 'M5 21V5M3 21h6M5 5l14 3M5 9l4-4M17 7.6V13M15.5 13h3M17 15v1.5a1.5 1.5 0 1 1-1.5 1.5',
  };
</script>

<svg width={tamanho} height={tamanho} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d={P[nome] ?? ''} />
</svg>
