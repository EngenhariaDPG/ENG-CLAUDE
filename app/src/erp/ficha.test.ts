// Testes das peças das fichas da fase 3 (docs/acabamento/fase-3.md). O código do requisito vai no
// nome do teste para o `tools/rastreio.py` achar.
import { describe, expect, it } from 'vitest';
import { caminhoDoCliente, caminhoDoItem, contratoEditavel, linkWhatsapp, orcamentoEditavel, osEditavel } from './ficha';
import { barraContrato, barraOrcamento, barraOs, barraProjeto } from './etapas';

describe('fichas da fase 3', () => {
  it('[F3-R01] o caminho do alto leva ao cliente e ao projeto', () => {
    expect(caminhoDoCliente('Condomínio Exemplo')).toEqual([{ rotulo: 'Clientes', href: '#/clientes' }, { rotulo: 'Condomínio Exemplo' }]);
    const c = caminhoDoItem({ id: 3, nome: 'Condomínio Exemplo' }, { id: 7, codigo: 'PRJ-2026-0001', dados: { titulo: 'Caldeira' } }, 'ORC-2026-0004');
    expect(c.map((p) => p.href ?? p.rotulo)).toEqual(['#/clientes', '#/clientes/3', '#/projetos/7', 'ORC-2026-0004']);
  });

  it('[F3-R10] sem projeto, o caminho pula direto do cliente para o item', () => {
    const c = caminhoDoItem({ id: 3, nome: 'Condomínio Exemplo' }, null, 'OS-2026-0001');
    expect(c.map((p) => p.rotulo)).toEqual(['Clientes', 'Condomínio Exemplo', 'OS-2026-0001']);
  });

  it('[F3-R02] a barra de etapas de cada coisa, com as situações fora do caminho no fim', () => {
    expect(barraOrcamento('enviado')).toEqual({ etapas: expect.any(Array), atual: 'enviado' });
    expect(barraOrcamento('recusado')).toMatchObject({ atual: 'enviado', fora: { rotulo: 'Recusado', tom: 'vermelho' } });
    expect(barraContrato('ativo').etapas.map((e) => e.id)).toEqual(['rascunho', 'ativo', 'encerrado']);
    expect(barraOs('cancelada').fora?.tom).toBe('vermelho');
    expect(barraProjeto('pausado')).toMatchObject({ atual: 'em_andamento', fora: { rotulo: 'Pausado' } });
  });

  it('[F3-R07] o orçamento só abre para editar no rascunho', () => {
    expect(orcamentoEditavel('rascunho')).toBe(true);
    expect(['enviado', 'aceito', 'recusado', 'substituido'].some((s) => orcamentoEditavel(s as never))).toBe(false);
  });

  it('[F3-R08] o contrato só abre para editar no rascunho', () => {
    expect(contratoEditavel('rascunho')).toBe(true);
    expect(contratoEditavel('ativo')).toBe(false);
  });

  it('[F3-R09] a OS concluída ou cancelada abre só para ler', () => {
    expect(osEditavel('aberta') && osEditavel('em_execucao')).toBe(true);
    expect(osEditavel('concluida') || osEditavel('cancelada')).toBe(false);
  });

  it('[F3-R04] o telefone do cliente vira link de WhatsApp', () => {
    expect(linkWhatsapp('(32) 99999-1234')).toBe('https://wa.me/5532999991234');
    expect(linkWhatsapp('123')).toBeNull();
  });
});
