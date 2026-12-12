// Os blocos da tela Hoje do ERP (fase 19). Dados fictícios.
import { describe, expect, it } from 'vitest';
import { blocosDoErp } from './blocos';
import type { DadosHoje } from './hoje';

function dados(): DadosHoje {
  return {
    contratos: { ativos: 4, a_renovar: 0, a_reajustar: 0, vencidas: 0, vencidas_valor: '0', proximas: 2, proximas_valor: '3000' },
    os: { hoje: 0, atrasadas: 0, proximos_7: 3, a_faturar: 0, a_faturar_valor: '0' },
    documentos: { vencidos: 0, vencendo: 0, lista: [] },
    projetos: { em_andamento: 7, atrasados: [], etapas: [] },
    inspecoes: { aviso_dias: 7, atrasadas: [], proximas: [], vindos_do_celular: 0, obras_no_cno: [] },
    doCrm: null,
    financeiro: null,
  } as unknown as DadosHoje;
}
const bloco = (l: ReturnType<typeof blocosDoErp>, caminho: string) => l.find((b) => b.caminho === caminho)!;

describe('blocos do ERP (fase 19)', () => {
  it('[F19-R01] um bloco por área, na ordem do menu, cada um com o ícone próprio; sem dados, só os ícones', () => {
    const l = blocosDoErp(null);
    expect(l.map((b) => b.caminho)).toEqual(['/projetos', '/clientes', '/orcamentos', '/contratos', '/os', '/equipamentos', '/obras',
      '/equipamentos/do-celular', '/equipamentos/modelos', '/documentos', '/financeiro']);
    expect(l.every((b) => !b.numero && !b.tom)).toBe(true);
  });

  it('[F19-R02] o número que pede ação em destaque; o vencido com o ponto vermelho', () => {
    const d = dados();
    expect(bloco(blocosDoErp(d), '/projetos')).toMatchObject({ numero: '7', texto: 'em andamento' });
    expect(bloco(blocosDoErp(d), '/projetos').tom).toBeUndefined();
    d.inspecoes.proximas = [{} as never, {} as never, {} as never];
    d.inspecoes.vindos_do_celular = 4;
    d.documentos.vencidos = 1;
    const l = blocosDoErp(d);
    expect(bloco(l, '/equipamentos')).toMatchObject({ numero: '3', texto: 'inspeções vencem em 7 dias', tom: 'alerta' });
    expect(bloco(l, '/equipamentos/do-celular')).toMatchObject({ numero: '4', texto: 'para importar', tom: 'alerta' });
    expect(bloco(l, '/documentos')).toMatchObject({ numero: '1', texto: 'vencido', tom: 'perigo' });
    d.inspecoes.atrasadas = [{} as never];
    expect(bloco(blocosDoErp(d), '/equipamentos')).toMatchObject({ numero: '1', texto: 'inspeção atrasada', tom: 'perigo' });
  });
});
