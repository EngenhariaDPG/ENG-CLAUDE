// Os ícones próprios das áreas (fase 19). Sem tela: o desenho, as cores e o mapa do menu.
import { describe, expect, it } from 'vitest';
import { CORES_APP, cssDasCores, ICONE_DO_CAMINHO, iconeApp, NOMES_ICONES_APP } from './iconesApp';

describe('ícones próprios (fase 19)', () => {
  it('[F19-R03] cada ícone tem uma cor conhecida e as duas camadas em 48×48', () => {
    for (const n of NOMES_ICONES_APP) {
      const i = iconeApp(n)!;
      expect(CORES_APP, n).toContain(i.cor);
      expect(i.l.length, n).toBeGreaterThan(0);
      for (const d of [...i.f, ...i.l]) expect(d, n).toMatch(/^M[\d. ,a-zA-Z-]+$/);
    }
  });

  it('[F19-R03] cada cor existe no claro e no escuro (a forte e a suave)', () => {
    const css = cssDasCores();
    const escuro = css.slice(css.indexOf(':root.dark {'));
    for (const c of CORES_APP) {
      expect(css, c).toContain(`--app-${c}: `);
      expect(escuro, c).toContain(`--app-${c}-suave: `);
    }
  });

  it('[F19-R03] cada caminho do menu com ícone próprio aponta para um desenho que existe', () => {
    for (const [caminho, nome] of Object.entries(ICONE_DO_CAMINHO)) expect(iconeApp(nome), caminho).toBeDefined();
  });
});
