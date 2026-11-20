// [F6-R07] Ícones da mesma família nos dois programas (docs/acabamento/fase-6.md): compara as listas
// de ícones. Lê o código das telas dos dois programas (Eng CRM em `src/`, Eng ERP em `src/erp/`,
// Financeiro em `src/complementos/`) e confere que há um conjunto só (`icones.ts`), que todo nome
// usado existe nele e que cada barra do topo tem o logotipo do seu programa.
import { describe, expect, it } from 'vitest';
import { ICONES } from './icones';
import { CANAIS } from '../formato';

const fontes = import.meta.glob('../../**/*.{svelte,ts}', { query: '?raw', import: 'default', eager: true }) as Record<string, string>;
const telas = Object.entries(fontes).filter(([k]) => !k.includes('/gerado/') && !k.endsWith('.test.ts'));

/** Os nomes de ícone que as telas usam: `<Icone nome="x">`, os textos dentro de `<Icone nome={…}>` e
 * os `icone: 'x'` dos menus. */
function nomesUsados(): Set<string> {
  const nomes = new Set<string>();
  for (const [, s] of telas) {
    for (const m of s.matchAll(/<Icone nome="([a-z-]+)"/g)) nomes.add(m[1]);
    for (const m of s.matchAll(/<Icone nome=\{([^}]*)\}/g)) for (const q of m[1].matchAll(/(?<!=== )'([a-z-]+)'/g)) nomes.add(q[1]); // (o 'x' de "k === 'x'" é uma condição, não um ícone)
    for (const m of s.matchAll(/\bicone: '([a-z-]+)'/g)) nomes.add(m[1]);
  }
  // os canais (Campanha, Lead): o ícone é o nome do canal; a ligação usa o telefone
  for (const k of Object.keys(CANAIS)) nomes.add(k === 'ligacao' ? 'telefone' : k);
  return nomes;
}

describe('[F6-R07] ícones da mesma família nos dois programas', () => {
  it('há um componente de ícone só, usado pelo CRM, pelo ERP e pelo Financeiro', () => {
    const componentes = Object.keys(fontes).filter((k) => k.endsWith('/Icone.svelte'));
    // (o glob dá os arquivos desta pasta, `lib/ui`, como `./`)
    expect(componentes).toEqual(['./Icone.svelte']);
  });

  it('nenhum outro arquivo tem uma tabela de desenhos de ícone', () => {
    const tabela = /Record<string, string> = \{\s*(\/\/[^\n]*\n\s*)*'?[a-z-]+'?: 'M[\d.]/;
    const outras = telas.filter(([k, s]) => !k.endsWith('/icones.ts') && tabela.test(s)).map(([k]) => k);
    expect(outras).toEqual([]);
  });

  it('todo ícone usado nas telas dos dois programas existe na família', () => {
    const faltam = [...nomesUsados()].filter((n) => !(n in ICONES));
    expect(faltam).toEqual([]);
  });

  it('cada desenho aparece uma vez só (uma coisa, um ícone)', () => {
    const vistos = new Map<string, string>();
    const repetidos: string[] = [];
    for (const [nome, d] of Object.entries(ICONES)) {
      const outro = vistos.get(d);
      if (outro && !(new Set([outro, nome]).has('x') && new Set([outro, nome]).has('fechar'))) repetidos.push(`${outro} = ${nome}`);
      vistos.set(d, nome);
    }
    expect(repetidos).toEqual([]);
  });

  it('cada barra do topo tem o logotipo do seu programa', () => {
    const crm = fontes['../../App.svelte'];
    const erp = fontes['../../erp/App.svelte'];
    expect(crm).toContain('data-logotipo');
    expect(erp).toContain('data-logotipo');
    expect(erp).toContain('/icone-erp.svg');
    expect(crm).not.toContain('/icone-erp.svg');
  });
});
