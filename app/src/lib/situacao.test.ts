// Testes das cinco cores de situação (fase 6 do acabamento, docs/acabamento/fase-6.md).
import { describe, expect, it } from 'vitest';
import { CLASSE_ETIQUETA, CLASSE_PONTO, COR_MAPA, CORES, ehCor } from './situacao';
import { TONS } from './formato';
import { STATUS as CONTRATO } from '../erp/telas/contrato/comum';
import { SITUACAO as DOCUMENTO } from '../erp/telas/documentos/comum';
import { STATUS as ORCAMENTO } from '../erp/telas/orcamento/comum';
import { STATUS as OS } from '../erp/telas/os/comum';
import { STATUS as PROJETO } from '../erp/telas/projetos/comum';
import { RESPOSTA as INSPECAO_RESPOSTA, SITUACAO as INSPECAO } from '../erp/telas/equipamentos/comum';
import { STATUS as FINANCEIRO } from '../complementos/financeiro/comum';
import { COR_GRAVIDADE } from './pendencias';

/** Todas as listas de situação dos dois programas: nome da lista → (estado → cor). */
const LISTAS: Record<string, Record<string, string>> = {
  'CRM (formato.TONS)': TONS,
  'ERP contrato': Object.fromEntries(Object.entries(CONTRATO).map(([k, [, c]]) => [k, c])),
  'ERP documento': Object.fromEntries(Object.entries(DOCUMENTO).map(([k, [, c]]) => [k, c])),
  'ERP orçamento': Object.fromEntries(Object.entries(ORCAMENTO).map(([k, [, c]]) => [k, c])),
  'ERP OS': Object.fromEntries(Object.entries(OS).map(([k, [, c]]) => [k, c])),
  'ERP projeto': Object.fromEntries(Object.entries(PROJETO).map(([k, [, c]]) => [k, c])),
  'ERP inspeção (F8-R03)': Object.fromEntries(Object.entries(INSPECAO).map(([k, [, c]]) => [k, c])),
  'ERP resposta do checklist': Object.fromEntries(Object.entries(INSPECAO_RESPOSTA).map(([k, [, c]]) => [k, c])),
  'Financeiro': Object.fromEntries(Object.entries(FINANCEIRO).map(([k, [, c]]) => [k, c])),
};

describe('cores de situação [F6-R01]', () => {
  it('as cinco cores têm etiqueta, ponto e cor de mapa', () => {
    expect(CORES).toEqual(['cinza', 'azul', 'amarelo', 'vermelho', 'verde']);
    for (const c of CORES) {
      expect(CLASSE_ETIQUETA[c]).toBeTruthy();
      expect(CLASSE_PONTO[c]).toBeTruthy();
      expect(COR_MAPA[c]).toMatch(/^#[0-9a-f]{6}$/);
    }
  });

  it('toda lista de situações usa só as cinco cores', () => {
    const fora: string[] = [];
    for (const [lista, mapa] of Object.entries(LISTAS)) {
      for (const [estado, cor] of Object.entries(mapa)) if (!ehCor(cor)) fora.push(`${lista}: ${estado} = ${cor}`);
    }
    expect(fora).toEqual([]);
  });

  it('o mesmo estado tem a mesma cor em todas as listas', () => {
    const vista = new Map<string, [string, string]>();
    const diferentes: string[] = [];
    for (const [lista, mapa] of Object.entries(LISTAS)) {
      for (const [estado, cor] of Object.entries(mapa)) {
        const antes = vista.get(estado);
        if (antes && antes[1] !== cor) diferentes.push(`${estado}: ${antes[0]} ${antes[1]} × ${lista} ${cor}`);
        else vista.set(estado, [lista, cor]);
      }
    }
    expect(diferentes).toEqual([]);
  });

  it('cancelado é cinza e concluído é verde em todo lugar', () => {
    for (const mapa of Object.values(LISTAS)) {
      for (const k of ['cancelado', 'cancelada']) if (mapa[k]) expect(mapa[k]).toBe('cinza');
      for (const k of ['concluido', 'concluida']) if (mapa[k]) expect(mapa[k]).toBe('verde');
    }
  });

  it('os pontos do "Precisa de você" usam as classes das cinco cores', () => {
    expect(Object.values(COR_GRAVIDADE).every((c) => Object.values(CLASSE_PONTO).includes(c))).toBe(true);
  });
});

describe('[F6-R01] as cores de situação não dependem do programa', () => {
  it('nenhuma usa o acento (no ERP ele é índigo; a situação tem a mesma cor nos dois)', () => {
    for (const c of CORES) {
      expect(CLASSE_ETIQUETA[c]).not.toContain('acento');
      expect(CLASSE_PONTO[c]).not.toContain('acento');
    }
  });
});
