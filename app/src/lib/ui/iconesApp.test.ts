// Os ícones próprios das áreas (fase 19). Sem tela: o desenho, as cores e o mapa do menu.
import { describe, expect, it } from 'vitest';
import { CORES_APP, coresApp, ICONE_DO_CAMINHO, iconeApp, NOMES_ICONES_APP } from './iconesApp';

describe('ícones próprios (fase 19)', () => {
  it('[F19-R03] cada ícone tem uma cor conhecida e as duas camadas em 48×48', () => {
    for (const n of NOMES_ICONES_APP) {
      const i = iconeApp(n)!;
      expect(CORES_APP, n).toContain(i.cor);
      expect(i.l.length, n).toBeGreaterThan(0);
      for (const d of [...i.f, ...i.l]) expect(d, n).toMatch(/^M[\d. ,a-zA-Z-]+$/);
    }
  });

  it('[F19-R03] cada cor tem a forte e a suave no claro e no escuro, em hexadecimal', () => {
    for (const c of CORES_APP) {
      const k = coresApp(c)!;
      for (const v of [...k.claro, ...k.escuro]) expect(v, c).toMatch(/^#[0-9a-f]{6}$/);
      expect(k.claro, c).toHaveLength(2);
      expect(k.escuro, c).toHaveLength(2);
    }
  });

  it('[F19-R03] cada caminho do menu com ícone próprio aponta para um desenho que existe', () => {
    for (const [caminho, nome] of Object.entries(ICONE_DO_CAMINHO)) expect(iconeApp(nome), caminho).toBeDefined();
  });
});
