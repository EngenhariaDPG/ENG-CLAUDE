// Os blocos da tela Hoje do Eng CRM (fase 19). Dados fictícios.
import { describe, expect, it } from 'vitest';
import { blocosDoCrm } from './blocos';
import type { DadosHojeCrm } from './hoje';

describe('blocos do CRM (fase 19)', () => {
  it('[F19-R01] um bloco por área do menu, com o ícone próprio; sem dados, só os ícones', () => {
    const l = blocosDoCrm(null);
    expect(l.map((b) => b.caminho)).toEqual(['/empresas', '/funil', '/entradas', '/propostas', '/carteira', '/parceiros', '/campanhas',
      '/licitacoes', '/obras-cno', '/radar', '/email', '/vendas']);
    expect(l.every((b) => b.iconeApp && !b.numero)).toBe(true);
  });

  it('[F19-R02] as entradas sem resposta e o retorno vencido pedem ação', () => {
    const d = {
      hoje: { hoje: '2026-12-11', followups: [{}], emails_pendentes: [], obras_cno_novas: 0, totais: { oportunidades_abertas: 5, funil_aberto: '1000' } },
      entradas: { sem_resposta: 3, atrasados: 0 },
      carteira: { resumo: { vencidos: 0, vencendo: 0, clientes: 8 } },
      enviadas: [],
    } as unknown as DadosHojeCrm;
    const l = blocosDoCrm(d);
    expect(l.find((b) => b.caminho === '/funil')).toMatchObject({ numero: '1', texto: 'retorno vencido', tom: 'perigo' });
    expect(l.find((b) => b.caminho === '/entradas')).toMatchObject({ numero: '3', texto: 'sem resposta', tom: 'alerta' });
    expect(l.find((b) => b.caminho === '/carteira')).toMatchObject({ numero: '8', texto: 'clientes' });
  });
});
