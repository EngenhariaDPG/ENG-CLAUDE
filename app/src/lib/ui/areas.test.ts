// Os testes do painel de áreas do topo (fase 21).
import { describe, expect, it } from 'vitest';
import { areaAtual, secoesDasAreas, type GrupoDeAreas } from './areas';

// grupos fictícios no formato do `menuPorGrupo()`, parecidos com os do ERP
const GRUPOS: GrupoDeAreas[] = [
  { id: 'hoje', rotulo: 'Hoje', itens: [{ caminho: '/', rotulo: 'Hoje', icone: 'inicio', tecla: '1' }] },
  { id: 'clientes', rotulo: 'Clientes', itens: [{ caminho: '/clientes', rotulo: 'Clientes', icone: 'clientes' }] },
  {
    id: 'vender',
    rotulo: 'Orçamentos e contratos',
    itens: [
      { caminho: '/orcamentos', rotulo: 'Orçamentos', icone: 'orcamento', tecla: '4' },
      { caminho: '/contratos', rotulo: 'Contratos', icone: 'contrato', tecla: '5' },
    ],
  },
  { id: 'os', rotulo: 'Ordens de serviço', itens: [{ caminho: '/os', rotulo: 'Ordens de serviço', icone: 'os' }] },
  { id: 'vazio', rotulo: 'Vazio', itens: [] },
];

describe('[F21-R02] as seções do painel de áreas', () => {
  it('mantém a ordem do menu e todas as telas', () => {
    const s = secoesDasAreas(GRUPOS);
    expect(s.flatMap((x) => x.itens.map((i) => i.caminho))).toEqual(['/', '/clientes', '/orcamentos', '/contratos', '/os']);
  });

  it('dá título só ao grupo de várias telas e junta os grupos de uma tela seguidos', () => {
    const s = secoesDasAreas(GRUPOS);
    expect(s.map((x) => x.titulo)).toEqual([null, 'Orçamentos e contratos', null]);
    expect(s[0].itens.map((i) => i.rotulo)).toEqual(['Hoje', 'Clientes']);
  });

  it('não cria seção para grupo vazio', () => {
    expect(secoesDasAreas([{ id: 'x', rotulo: 'X', itens: [] }])).toEqual([]);
  });
});

describe('[F21-R01] o nome da área aberta ao lado do botão', () => {
  it('acha a tela ativa', () => {
    expect(areaAtual(GRUPOS, (c) => c === '/contratos')?.rotulo).toBe('Contratos');
  });

  it('prefere o caminho mais específico', () => {
    const g: GrupoDeAreas[] = [
      { id: 'a', rotulo: 'A', itens: [{ caminho: '/equipamentos', rotulo: 'Equipamentos', icone: 'equipamento' }] },
      { id: 'b', rotulo: 'B', itens: [{ caminho: '/equipamentos/modelos', rotulo: 'Modelos', icone: 'modelo' }] },
    ];
    expect(areaAtual(g, (c) => c.startsWith('/equipamentos'))?.rotulo).toBe('Modelos');
  });

  it('a rota aberta ganha da seção (a aba Obras dentro de Equipamentos)', () => {
    const g: GrupoDeAreas[] = [
      {
        id: 'equipamentos',
        rotulo: 'Equipamentos',
        itens: [
          { caminho: '/equipamentos', rotulo: 'Equipamentos', icone: 'equipamento' },
          { caminho: '/obras', rotulo: 'Obras', icone: 'equipamento' },
        ],
      },
    ];
    expect(areaAtual(g, (c) => c === '/equipamentos', '/obras')?.rotulo).toBe('Obras');
    expect(areaAtual(g, (c) => c === '/equipamentos', '/equipamentos/:id')?.rotulo).toBe('Equipamentos');
  });

  it('fora das telas do menu não mostra nome', () => {
    expect(areaAtual(GRUPOS, () => false)).toBeNull();
  });
});
