import { describe, expect, it } from 'vitest';
import { donoDaRota, pertence, programa } from './programas';

describe('programas do Eng (só o Comercial, ADR 0025)', () => {
  it('as rotas são do Comercial, o painel inclusive', () => {
    expect(donoDaRota('/')).toBe('comercial');
    expect(donoDaRota('/empresas/12')).toBe('comercial');
    expect(donoDaRota('/agenda')).toBe('comercial');
    expect(donoDaRota('/oportunidades/3')).toBe('comercial');
    expect(donoDaRota('/leads/9')).toBe('comercial');
    expect(donoDaRota('/config/servicos')).toBe('comercial');
  });

  it('as configurações valem em qualquer programa; o que saiu não tem dono', () => {
    expect(donoDaRota('/config')).toBeNull();
    expect(donoDaRota('/config?secao=ia')).toBeNull();
    expect(pertence(programa('comercial'), '/config')).toBe(true);
    expect(donoDaRota('/projetos')).toBeNull();
    expect(donoDaRota('/os/4')).toBeNull();
    expect(donoDaRota('/financeiro')).toBeNull();
    // "empresas" não confunde com "empresas-x"
    expect(donoDaRota('/empresas-x')).toBeNull();
  });

  it('programa desconhecido (o lançador e os que saíram) mostra tudo', () => {
    expect(programa(undefined).id).toBe('tudo');
    expect(programa('lancador').id).toBe('tudo');
    expect(programa('tecnico').id).toBe('tudo');
    expect(programa('legacy').id).toBe('tudo');
    expect(pertence(programa(undefined), '/qualquer')).toBe(true);
  });
});
