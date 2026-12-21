// [F31-R01] os períodos rápidos e a busca da aba Vistorias.
import { describe, expect, it } from 'vitest';
import type { GrupoVistorias, VistoriaNaLista } from '../../gerado/api';
import { buscar, periodo } from './vistorias';

describe('[F31-R01] períodos rápidos', () => {
  it('este mês, mês passado (virando o ano), três meses e o ano', () => {
    expect(periodo('mes', '2026-12-21')).toEqual({ de: '2026-12-01', ate: '2026-12-31' });
    expect(periodo('mes', '2028-02-10')).toEqual({ de: '2028-02-01', ate: '2028-02-29' });
    expect(periodo('mes_passado', '2027-01-15')).toEqual({ de: '2026-12-01', ate: '2026-12-31' });
    expect(periodo('tres_meses', '2027-01-15')).toEqual({ de: '2026-11-01', ate: '2027-01-31' });
    expect(periodo('ano', '2026-12-21')).toEqual({ de: '2026-01-01', ate: '2026-12-31' });
  });
});

describe('[F31-R01] busca', () => {
  const v = (id: number, cliente: string, obra: string): VistoriaNaLista => ({
    id, codigo: `INS-2026-000${id}`, data: '2026-12-01', equipamento_id: id, equipamento: `Elevador ${id}`, tipo: 'Elevador cremalheira',
    parceiro_id: 1, cliente, obra_id: 1, obra, rt_nome: null, conformes: 1, nao_conformes: 0, nao_se_aplica: 0,
    pendencias_abertas: 0, pendencias_corrigidas: 0,
  });
  const grupos: GrupoVistorias[] = [
    { chave: '1', titulo: 'Ágape', vistorias: [v(1, 'Ágape Locações', 'Obra Norte'), v(2, 'Ágape Locações', 'Obra Sul')] },
    { chave: '2', titulo: 'Zeta', vistorias: [v(3, 'Zeta Locações', 'Obra Norte')] },
  ];
  it('sem acento, por obra e por código; o grupo vazio sai', () => {
    expect(buscar(grupos, '')).toBe(grupos);
    expect(buscar(grupos, 'agape').flatMap((g) => g.vistorias.map((x) => x.id))).toEqual([1, 2]);
    expect(buscar(grupos, 'norte').map((g) => g.vistorias.length)).toEqual([1, 1]);
    expect(buscar(grupos, 'INS-2026-0003').map((g) => g.chave)).toEqual(['2']);
  });
});
