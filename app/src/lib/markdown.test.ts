import { describe, expect, it } from 'vitest';
import { ancora, paraHtml, secoes } from './markdown';

describe('markdown dos manuais', () => {
  it('títulos, parágrafos, listas, negrito e código', () => {
    const h = paraHtml('## Contratos\n\nO contrato nasce em **rascunho**\ne vira `ativo`.\n\n- um\n- dois\n  continua\n\n1. primeiro\n2. segundo');
    expect(h).toContain('<h3 id="contratos">Contratos</h3>');
    expect(h).toContain('<p>O contrato nasce em <b>rascunho</b> e vira <code>ativo</code>.</p>');
    expect(h).toContain('<ul><li>um</li><li>dois continua</li></ul>');
    expect(h).toContain('<ol><li>primeiro</li><li>segundo</li></ol>');
  });
  it('escapa o HTML do texto', () => {
    expect(paraHtml('<script>alert(1)</script>')).toBe('<p>&lt;script&gt;alert(1)&lt;/script&gt;</p>');
  });
  it('seções pelos títulos ##', () => {
    const s = secoes('# Manual\n\nAbertura.\n\n## Ordens de serviço\n\nTexto da OS.\n\n## Backup\n\nTodo dia.');
    expect(s.map((x) => x.titulo)).toEqual(['Começo', 'Ordens de serviço', 'Backup']);
    expect(s[1].id).toBe('ordens-de-servico');
    expect(ancora('Integração com o Eng CRM')).toBe('integracao-com-o-eng-crm');
  });
});
