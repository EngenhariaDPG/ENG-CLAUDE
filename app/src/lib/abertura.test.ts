// [F7-R07] A tela de abertura igual nos dois programas (docs/acabamento/fase-7.md): o mesmo componente,
// o nome de cada programa e a etapa com o mesmo texto.
import { describe, expect, it } from 'vitest';
import { ABERTURA, etapaDaAbertura } from './abertura';

const fontes = import.meta.glob(['../App.svelte', '../erp/App.svelte'], { query: '?raw', import: 'default', eager: true }) as Record<string, string>;

describe('[F7-R07] tela de abertura igual nos dois', () => {
  it('os dois programas usam o componente Abertura com o programa deles', () => {
    expect(fontes['../App.svelte']).toContain('<Abertura programa="crm"');
    expect(fontes['../erp/App.svelte']).toContain('<Abertura programa="erp"');
    // nenhum texto de etapa escrito à mão na tela de abertura
    for (const s of Object.values(fontes)) expect(s).not.toMatch(/<Abertura[^>]*etapa="/);
  });

  it('o nome de cada programa aparece na abertura', () => {
    expect(ABERTURA.crm.nome).toBe('Eng CRM');
    expect(ABERTURA.erp.nome).toBe('Eng ERP');
  });

  it('a etapa tem o mesmo texto nos dois, com o nome de cada um', () => {
    expect(etapaDaAbertura('crm', null)).toBe('Ligando o Eng CRM…');
    expect(etapaDaAbertura('erp', null)).toBe('Ligando o Eng ERP…');
    for (const s of [{ etapa: 'Preparando o banco de dados pela primeira vez (cerca de 1 minuto)…' }, { etapa: null }, {}]) {
      expect(etapaDaAbertura('crm', s)).toBe(etapaDaAbertura('erp', s));
    }
    expect(etapaDaAbertura('crm', { etapa: null })).toBe('Ligando o banco de dados…');
  });
});
