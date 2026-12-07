// Testes das peças da tela dos modelos de checklist da fase 11 (docs/acabamento/fase-11.md). O código do requisito
// vai no nome do teste para o `tools/rastreio.py` achar.
import { describe, expect, it } from 'vitest';
import { BLOCOS, copiar, laudoPadrao, mover, modeloNovo, nomeDaOrigem, PARTES, relatorioPadrao, TEMAS, tirar } from './comum';

describe('modelos de checklist da fase 11', () => {
  it('[F11-R02] subir, descer, copiar e tirar a pergunta', () => {
    const l = [{ id: 'a', texto: 'A' }, { id: 'b', texto: 'B' }, { id: 'c', texto: 'C' }];
    expect(mover(l, 1, -1).map((i) => i.id)).toEqual(['b', 'a', 'c']);
    expect(mover(l, 2, 1)).toBe(l);
    const copiada = copiar(l, 0, (i) => ({ ...i, id: '' }));
    expect(copiada.map((i) => i.id)).toEqual(['a', '', 'b', 'c']);
    expect(copiada[1].texto).toBe('A');
    expect(tirar(l, 1).map((i) => i.id)).toEqual(['a', 'c']);
    expect(modeloNovo().assinaturas[0]).toEqual({ papel: 'Responsável técnico', obrigatoria: true });
  });

  it('[F11-R03] o relatório padrão e o bloco novo de cada tipo', () => {
    // o mesmo de `Layout::padrao` no Rust: cabeçalho, dados, checklist, pendências, observações e assinaturas
    expect(relatorioPadrao().blocos.map((b) => b.bloco)).toEqual(['cabecalho', 'dados', 'checklist', 'pendencias', 'texto', 'resumo_pendencias', 'assinaturas']);
    for (const b of BLOCOS) expect(b.novo().bloco).toBe(b.tipo);
    expect(BLOCOS.map((b) => b.tipo)).toContain('pagina');
  });

  it('[F11-R07] os temas prontos: cada parte na faixa do servidor e com a cor #rrggbb', () => {
    expect(TEMAS.length).toBeGreaterThanOrEqual(5);
    for (const t of TEMAS) {
      const a = t.aplicar();
      expect(a.tema).toBe(t.nome);
      expect(a.cor).toMatch(/^#[0-9a-f]{6}$/);
      for (const p of PARTES) {
        expect(a[p.chave].tamanho).toBeGreaterThanOrEqual(p.min);
        expect(a[p.chave].tamanho).toBeLessThanOrEqual(p.max);
        expect(a[p.chave].cor).toMatch(/^#[0-9a-f]{6}$/);
      }
    }
    // o relatório de sempre usa o primeiro tema (o mesmo de `Layout::padrao`)
    expect(relatorioPadrao().titulos).toEqual({ fonte: 'helvetica', tamanho: 16, cor: '#111827', negrito: true });
  });

  it('[F12-R02] o laudo padrão e o bloco de conclusão só no laudo', () => {
    // o mesmo de `Layout::laudo_padrao` no Rust
    expect(laudoPadrao().blocos.map((b) => b.bloco)).toEqual(['cabecalho', 'dados', 'texto', 'texto', 'texto', 'checklist', 'pendencias', 'conclusao', 'fotos', 'assinaturas']);
    expect(BLOCOS.filter((b) => b.soLaudo).map((b) => b.tipo)).toEqual(['conclusao']);
    expect(relatorioPadrao().blocos.some((b) => b.bloco === 'conclusao')).toBe(false);
    expect(modeloNovo().laudo.blocos[0]).toMatchObject({ titulo: 'Laudo técnico {laudo}' });
  });

  it('[F11-R04] o nome de cada origem de imagem', () => {
    const bib = [{ id: 4, nome: 'Selo do CREA' }];
    expect(nomeDaOrigem('logo_cliente', bib)).toBe('Logo do cliente do equipamento');
    expect(nomeDaOrigem('biblioteca:4', bib)).toBe('Selo do CREA');
    expect(nomeDaOrigem('biblioteca:9', bib)).toBe('Imagem 9');
  });
});
