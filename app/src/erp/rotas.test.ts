// As áreas do botão Áreas do ERP (fase 21): o menu e as abas com ícone próprio, os mesmos blocos da tela Hoje.
import { describe, expect, it, vi } from 'vitest';
import { blocosDoErp } from './blocos';

// a tela de Ajuda lê o manual do ERP (fora da pasta do front, que o vitest não serve); aqui ela não importa
vi.mock('./telas/Ajuda.svelte', () => ({ default: {} }));

import { areasPorGrupo, menuPorGrupo } from './rotas';

describe('[F21-R02] as áreas do painel do ERP', () => {
  const caminhos = areasPorGrupo().flatMap((g) => g.itens.map((i) => i.caminho));

  it('tem todas as telas do menu', () => {
    for (const g of menuPorGrupo()) for (const i of g.itens) expect(caminhos).toContain(i.caminho);
  });

  it('tem todos os blocos da tela Hoje', () => {
    for (const b of blocosDoErp(null)) expect(caminhos).toContain(b.caminho);
  });

  it('põe as abas com ícone próprio logo depois de Equipamentos, sem o Calendário', () => {
    const equipamentos = areasPorGrupo().find((g) => g.id === 'equipamentos')!;
    expect(equipamentos.itens.map((i) => i.caminho)).toEqual(['/equipamentos', '/obras', '/equipamentos/do-celular', '/equipamentos/modelos']);
  });
});
