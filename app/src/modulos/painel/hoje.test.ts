// Testes da lista "Precisa de você" do CRM (2.43, docs/acabamento/fase-4.md). Dados fictícios.
import { describe, expect, it } from 'vitest';
import { pendenciasCrm, propostasSemRetorno, type DadosHojeCrm } from './hoje';

/** Um painel vazio com o que o teste pedir por cima (os tipos completos são grandes demais aqui). */
function dados(extra: { hoje?: object; entradas?: object; carteira?: object; enviadas?: object[] } = {}): DadosHojeCrm {
  return {
    hoje: {
      hoje: '2026-11-20', atividades: [], followups: [], sem_followup: [], emails_pendentes: [], propostas_expiradas_agora: 0,
      totais: { funil_aberto: '0', funil_ponderado: '0', oportunidades_abertas: 0 },
      agenda: { hoje: '2026-11-20', dia_util: true, atrasadas: [], de_hoje: [], proximas: [], concluidas_hoje: 0, resumo: [] },
      obras_cno_novas: 0,
      ...extra.hoje,
    },
    entradas: { sem_resposta: 0, atrasados: 0, canais: [], custos: [], ...extra.entradas },
    carteira: {
      resumo: { clientes: 0, a_entregar: 0, vencendo: 0, valor_vencendo: '0', vencidos: 0, valor_vencidos: '0', ...extra.carteira },
      visoes: [], ofertas: [], depoimentos: [],
    },
    enviadas: extra.enviadas ?? [],
  } as unknown as DadosHojeCrm;
}

const oport = (id: number, titulo: string) => ({ id, titulo, empresa_nome: 'Empresa Exemplo', valor_estimado: '1000', proxima_atividade_em: '2026-11-18' });

describe('Hoje do CRM [F4-R01]', () => {
  it('junta retornos, entradas, e-mails, propostas sem retorno e renovações numa lista, a mais urgente no alto', () => {
    const l = pendenciasCrm(dados({
      hoje: { followups: [oport(1, 'PMOC do bloco A')], sem_followup: [oport(2, 'Laudo NR-13')], emails_pendentes: [{ id: 9, de: 'contato@exemplo.com.br', nome_de: 'Ana Exemplo' }] },
      entradas: { sem_resposta: 3, atrasados: 0 },
      carteira: { vencidos: 2, valor_vencidos: '4000', vencendo: 1, valor_vencendo: '900' },
      enviadas: [
        { id: 5, codigo: 'P-0005', empresa_nome: 'Empresa Exemplo', enviada_em: '2026-11-01T10:00:00', respondida_em: null },
        { id: 6, codigo: 'P-0006', empresa_nome: 'Empresa Exemplo', enviada_em: '2026-11-18T10:00:00', respondida_em: null },
      ],
    }));
    const chaves = l.map((p) => p.chave);
    // os vencidos (perigo) vêm antes dos que pedem atenção (alerta) e do "para saber" (normal)
    expect(chaves.slice(0, 2)).toEqual(['ret-1', 'carteira-vencidos']);
    expect(chaves).toContain('entradas');
    expect(chaves).toContain('emails');
    expect(chaves).toContain('prop-5');
    expect(chaves).not.toContain('prop-6'); // enviada há 2 dias: ainda não cobra
    expect(chaves[chaves.length - 1]).toBe('carteira-vencendo');
    // cada linha leva à tela que resolve, já filtrada quando a lista tem filtro
    expect(l.find((p) => p.chave === 'entradas')?.caminho).toBe('/entradas?situacao=nova');
    expect(l.find((p) => p.chave === 'carteira-vencidos')?.caminho).toBe('/carteira?visao=vencidos');
    expect(l.find((p) => p.chave === 'ret-1')?.caminho).toBe('/oportunidades/1');
  });

  it('sem nada pendente, a lista fica vazia', () => {
    expect(pendenciasCrm(dados())).toEqual([]);
  });

  it('proposta respondida não entra como sem retorno', () => {
    const d = dados({ enviadas: [{ id: 7, codigo: 'P-0007', enviada_em: '2026-10-01T10:00:00', respondida_em: '2026-10-05T10:00:00' }] });
    expect(propostasSemRetorno(d)).toEqual([]);
  });
});
