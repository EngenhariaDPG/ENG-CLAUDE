// [F32-R01] a mudança pronta para ir de novo; [F32-R02] a cópia de segurança; [F32-R03] a cópia anterior guardada.
import { describe, expect, it } from 'vitest';
import type { DadosCampo, MudancaCampo } from '../erp/gerado/api';
import { anteriorAGuardar, citaOComputadorAntigo, montarCopia, nomeDaCopia, paraBase64, paraReenviar, resumoDaCopia } from './recuperacao';
import type { MudancaNaFila } from './visao';

const mudanca = (m: MudancaCampo, extra: Partial<MudancaNaFila> = {}): MudancaNaFila =>
  ({ uuid: 'u1', feita_em: '2026-12-01T10:00:00', mudanca: m, enviada: true, erro: 'O ERP respondeu 500', ...extra });

describe('[F32-R01] enviar tudo de novo', () => {
  it('desmarca o envio e o erro, sem mexer no original', () => {
    const m = mudanca({ tipo: 'cliente_novo', dados: { local_id: -1, nome: 'Locadora Exemplo' } });
    const r = paraReenviar(m);
    expect([r.enviada, r.erro]).toEqual([false, null]);
    expect(r.mudanca).toEqual(m.mudanca);
    expect(m.enviada).toBe(true);
  });
  it('o anexo volta a citar a cópia do celular, para subir ao cofre novo', () => {
    const arquivo = { tipo: 'art', titulo: 'ART', nome_arquivo: 'art.pdf', sha256: 'a'.repeat(64), extensao: 'pdf' };
    const r = paraReenviar(mudanca({ tipo: 'arquivo', dados: { equipamento: -3, arquivo } }, { anexo: 'anexo-123' }));
    expect(r.mudanca.tipo === 'arquivo' && [r.mudanca.dados.arquivo.sha256, r.mudanca.dados.arquivo.extensao]).toEqual(['anexo-123', '']);
  });
});

describe('[F32-R02] a cópia de segurança', () => {
  const lojas = {
    estado: [['pareamento', { url: 'http://192.168.0.10:8797', chave: 'segredo-do-pareamento' }], ['dados', { empresa: 'X' }]] as [string, unknown][],
    fila: [], mudancas: [['u1', { enviada: true }]] as [string, unknown][], fotos: [['local-1', 'data:image/jpeg;base64,AA']] as [string, unknown][], arquivos: [],
  };
  it('leva tudo, menos a chave do pareamento', () => {
    const c = montarCopia(lojas, '2026-12-22T17:40:00Z', '1.11.0');
    expect(c.formato).toBe('eng-campo-copia');
    expect(JSON.stringify(c)).not.toContain('segredo-do-pareamento');
    expect(c.lojas.estado[0]).toEqual(['pareamento', { url: 'http://192.168.0.10:8797' }]);
    expect(c.lojas.fotos).toHaveLength(1);
    expect(resumoDaCopia(c)).toBe('1 mudança(s), 0 inspeção(ões) para enviar, 1 foto(s) e 0 arquivo(s)');
  });
  it('o nome com a data e a hora; o base64 com acento volta igual', () => {
    expect(nomeDaCopia(new Date(2026, 11, 22, 17, 5))).toBe('eng-campo-copia-2026-12-22-1705.json');
    const texto = 'Inspeção ' + 'á'.repeat(70000);
    const bytes = Uint8Array.from(atob(paraBase64(texto)), (c) => c.charCodeAt(0));
    expect(new TextDecoder().decode(bytes)).toBe(texto);
  });
});

describe('[F32-R03] a cópia anterior', () => {
  const dados = (n: number) => ({ equipamentos: Array(n).fill({}), clientes: [], obras: [] }) as unknown as DadosCampo;
  it('guarda a de agora quando a nova tem menos cadastros', () => {
    expect(anteriorAGuardar(dados(5), dados(0), undefined)).toEqual(dados(5));
    expect(anteriorAGuardar(dados(5), dados(5), undefined)).toBeNull();
    expect(anteriorAGuardar(null, dados(0), undefined)).toBeNull();
  });
  it('não troca uma anterior maior por uma menor', () => {
    expect(anteriorAGuardar(dados(3), dados(0), dados(5))).toBeNull();
    expect(anteriorAGuardar(dados(6), dados(0), dados(5))).toEqual(dados(6));
  });
});

describe('[F32-R01] o que cita o computador antigo não vai', () => {
  const d = { equipamentos: [{ resumo: { id: 7 }, pendencias: [{ id: 40 }] }], obras: [{ id: 2 }], clientes: [{ id: 1 }], tipos: [{ id: 1 }] } as unknown as DadosCampo;
  it('o id do celular (negativo) e o que o ERP novo tem passam', () => {
    const ida = mudanca({ tipo: 'ida', dados: { equipamento: -3, obra: 2, liberacao_inicial: '2026-12-01' } });
    expect(citaOComputadorAntigo(ida, d)).toEqual([]);
  });
  it('a obra e a pendência que só o ERP antigo tinha seguram a mudança', () => {
    const ida = mudanca({ tipo: 'ida', dados: { equipamento: 7, obra: 9, liberacao_inicial: '2026-12-01' } });
    expect(citaOComputadorAntigo(ida, d)).toEqual(['obra 9']);
    const insp = mudanca({ tipo: 'inspecao', dados: { equipamento: -3, inspecao: { uuid: 'i', equipamento_id: -3, data: '2026-12-01', itens: [],
      pendencias: [{ pendencia_id: 41, corrigida: true, fotos: [] }], assinaturas: [], fora_do_checklist: [] } } } as unknown as MudancaCampo);
    expect(citaOComputadorAntigo(insp, d)).toEqual(['pendência 41']);
    expect(citaOComputadorAntigo(ida, null)).toEqual(['equipamento 7', 'obra 9']);
  });
});
