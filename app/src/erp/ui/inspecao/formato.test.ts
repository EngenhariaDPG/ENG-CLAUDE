// Testes do formato da pergunta na tela da inspeção (fase 11, docs/acabamento/fase-11.md): o espelho de
// `checklist.rs`. O código do requisito vai no nome do teste para o `tools/rastreio.py` achar.
import { describe, expect, it } from 'vitest';
import { faixa, faltaFoto, nomeDoResponsavel, numero, respostaDoValor, textoDaPendencia, trocaDeResponsavel, valorParaLer } from './formato';

describe('formato da pergunta (fase 11)', () => {
  it('[F11-R05] a medição: a vírgula, a faixa e a resposta pelo valor', () => {
    const med = { formato: 'medicao' as const, unidade: 'V', minimo: 200, maximo: 240 };
    expect(numero(' 12,5 ')).toBe(12.5);
    expect(numero('doze')).toBeNull();
    expect(respostaDoValor(med, '220')).toBe('conforme');
    expect(respostaDoValor(med, '245,5')).toBe('nao_conforme');
    expect(respostaDoValor(med, '')).toBeNull();
    expect(faixa(med)).toBe('de 200 a 240 V');
    expect(faixa({ formato: 'medicao', unidade: 'ohm', maximo: 10 })).toBe('até 10 ohm');
    expect(valorParaLer(med, '232')).toBe('232 V (de 200 a 240 V)');
  });

  it('[F11-R05] o sim ou não, a lista, o texto e a conformidade', () => {
    expect(respostaDoValor({ formato: 'sim_nao', esperado: true }, 'nao')).toBe('nao_conforme');
    expect(respostaDoValor({ formato: 'sim_nao', esperado: null }, 'sim')).toBe('informado');
    expect(valorParaLer({ formato: 'sim_nao' }, 'nao')).toBe('Não');
    expect(respostaDoValor({ formato: 'lista', opcoes: ['A', 'B'] }, 'B')).toBe('informado');
    expect(respostaDoValor({ formato: 'lista', opcoes: ['A', 'B'] }, 'C')).toBeNull();
    expect(respostaDoValor({ formato: 'texto' }, '  ')).toBeNull();
    expect(respostaDoValor({}, 'sim')).toBeNull();
  });

  it('[F11-R05] a foto obrigatória trava até ter foto, menos no "não se aplica"', () => {
    expect(faltaFoto({ foto_obrigatoria: true, resposta: 'conforme', fotos: [] })).toBe(true);
    expect(faltaFoto({ foto_obrigatoria: true, resposta: 'nao_se_aplica', fotos: [] })).toBe(false);
    expect(faltaFoto({ foto_obrigatoria: true, resposta: 'conforme', fotos: [{}] })).toBe(false);
  });
});

describe('a pendência fora do checklist (fase 14)', () => {
  it('[F14-R02] a categoria vai antes do texto; sem categoria, só o texto', () => {
    expect(textoDaPendencia({ texto: ' Corrimão solto ', categoria: 'Guarda-corpo' })).toBe('Guarda-corpo: Corrimão solto');
    expect(textoDaPendencia({ texto: 'Corrimão solto', categoria: '  ' })).toBe('Corrimão solto');
    expect(textoDaPendencia({ texto: 'x'.repeat(400), categoria: null })).toHaveLength(300);
  });
});

describe('quem resolve a pendência (fase 18)', () => {
  it('[F18-R01] a resposta leva o responsável só quando o RT trocou; a antiga é do dono', () => {
    expect(trocaDeResponsavel('obra', undefined)).toBe('obra');
    expect(trocaDeResponsavel('dono', undefined)).toBeNull();
    expect(trocaDeResponsavel('dono', 'obra')).toBe('dono');
    expect(trocaDeResponsavel('obra', 'obra')).toBeNull();
    expect(trocaDeResponsavel(null, 'obra')).toBeNull();
  });

  it('[F18-R03] o nome de quem resolve: o dono pelo nome, ou "Obra"', () => {
    expect(nomeDoResponsavel('dono', 'JF Locações Exemplo')).toBe('JF Locações Exemplo');
    expect(nomeDoResponsavel(undefined, ' ')).toBe('Dono do equipamento');
    expect(nomeDoResponsavel('obra', 'JF Locações Exemplo')).toBe('Obra');
  });
});
