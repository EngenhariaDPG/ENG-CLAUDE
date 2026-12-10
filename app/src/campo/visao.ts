// A visão do Eng Campo (fase 8, F8-R11 e F8-R12): a cópia do ERP com as mudanças que o RT fez no celular
// por cima, para as telas mostrarem a ficha "já com a mudança" antes da importação (F8-R12 passo 5).
//
// Sem banco e sem tela: só regras (os testes ficam em `visao.test.ts`).
//
// Ids provisórios: a coisa nova do celular (cliente, obra, equipamento) tem um id negativo. Quando o ERP
// aceita a coisa nova, a cópia do ERP traz o id de verdade (`dados.mudancas`: local_id → resultado_id) e a
// visão troca o provisório por ele nas mudanças que ainda esperam.

import type {
  ClienteNoCampo, DadosCampo, DadosObra, EquipamentoNoCampo, MudancaCampo, ObraNoCampo, ResumoEquipamento, TipoNoCampo,
} from '../erp/gerado/api';

/** Uma mudança como o celular guarda e manda (`MudancaRecebida` no ERP). */
export interface MudancaRecebida {
  uuid: string;
  /** Quando o RT fez (data e hora local, sem fuso: `2026-11-27T08:00:00`). */
  feita_em: string;
  mudanca: MudancaCampo;
}

/** Uma mudança na fila do celular: `enviada` = já foi para o ERP e espera a importação lá. */
export interface MudancaNaFila extends MudancaRecebida {
  enviada: boolean;
  /** O último erro da sincronia. */
  erro?: string | null;
  /** A chave do arquivo anexado no celular (`anexo-…`), para abrir antes da importação. */
  anexo?: string;
}

/** A cópia do ERP com as mudanças do celular por cima. */
export interface Visao {
  equipamentos: EquipamentoNoCampo[];
  clientes: ClienteNoCampo[];
  obras: ObraNoCampo[];
  /** Os equipamentos com mudança que ainda não entrou no ERP. */
  pendentes: Set<number>;
  /** As obras novas ou corrigidas no celular (os ids das obras não se misturam com os dos equipamentos). */
  obrasPendentes: Set<number>;
  /** Os clientes novos do celular. */
  clientesPendentes: Set<number>;
}

/** Um id provisório: negativo, sorteado (único o bastante e inteiro seguro no JavaScript). */
export function idProvisorio(): number {
  return -(Date.now() * 1000 + Math.floor(Math.random() * 1000));
}

/** "Agora" como o ERP lê (`NaiveDateTime`, sem fuso). */
export function agoraLocal(): string {
  const d = new Date();
  const p = (n: number) => String(n).padStart(2, '0');
  return `${d.getFullYear()}-${p(d.getMonth() + 1)}-${p(d.getDate())}T${p(d.getHours())}:${p(d.getMinutes())}:${p(d.getSeconds())}`;
}

/** O id do ERP de um provisório já aceito (senão o próprio número). */
export function resolvedor(d: DadosCampo | null): (id: number) => number {
  const mapa = new Map<number, number>();
  for (const m of d?.mudancas ?? []) {
    if (m.situacao === 'aceita' && m.local_id != null && m.resultado_id != null) mapa.set(m.local_id, m.resultado_id);
  }
  return (id) => (id < 0 ? (mapa.get(id) ?? id) : id);
}

/** As mudanças que o ERP já resolveu (aceitou ou recusou): o celular apaga da fila. */
export function resolvidas(d: DadosCampo, fila: MudancaNaFila[]): { aceitas: MudancaNaFila[]; recusadas: MudancaNaFila[] } {
  const situacao = new Map(d.mudancas.map((m) => [m.uuid, m.situacao]));
  return {
    aceitas: fila.filter((m) => situacao.get(m.uuid) === 'aceita'),
    recusadas: fila.filter((m) => situacao.get(m.uuid) === 'recusada'),
  };
}

const OBRA_VAZIA: DadosObra = {
  nome: '', endereco: null, cidade: null, uf: null, construtora: null, contato_nome: null, contato_telefone: null, observacoes: null,
};

/** O equipamento novo do celular no formato da cópia do ERP. */
function equipamentoNovo(local_id: number, e: Extract<MudancaCampo, { tipo: 'equipamento_novo' }>['dados']['equipamento'],
  tipo: TipoNoCampo | undefined, cliente: string): EquipamentoNoCampo {
  const resumo: ResumoEquipamento = {
    id: local_id, codigo: 'novo', identificacao: e.identificacao, tipo_id: e.tipo_id, tipo_nome: tipo?.dados.nome ?? 'tipo',
    parceiro_id: e.cliente, parceiro_nome: cliente, numero_serie: e.numero_serie, obra_id: null, obra_nome: null,
    construtora: null, liberacao_inicial: null, periodicidade: tipo?.dados.periodicidade ?? null, ultima_inspecao: null,
    proxima: null, situacao: null, arquivado: false,
  };
  return {
    resumo,
    dados: { parceiro_id: e.cliente, tipo_id: e.tipo_id, identificacao: e.identificacao, fabricante: e.fabricante, modelo: e.modelo,
      numero_serie: e.numero_serie, capacidade: e.capacidade, campos: {}, observacoes: e.observacoes },
    tipo: tipo?.dados ?? { nome: 'tipo', campos: [], checklist: [], periodicidade: { numero: 1, unidade: 'meses' } },
    obra: null,
    checklist: tipo?.dados.checklist ?? [],
    pendencias: [],
  };
}

/** Uma cópia simples (as fichas da visão não mexem na cópia do ERP). */
const copia = <T>(x: T): T => JSON.parse(JSON.stringify(x));

/**
 * A cópia do ERP com as mudanças por cima, na ordem em que o RT fez. Mudança de equipamento: a obra, a
 * liberação e a ficha mudam, e o prazo calculado pelo ERP some (volta na próxima sincronia).
 */
export function montarVisao(d: DadosCampo | null, fila: MudancaNaFila[]): Visao {
  const v: Visao = {
    equipamentos: copia(d?.equipamentos ?? []),
    clientes: copia(d?.clientes ?? []),
    obras: copia(d?.obras ?? []),
    pendentes: new Set(),
    obrasPendentes: new Set(),
    clientesPendentes: new Set(),
  };
  const id = resolvedor(d);
  const obra = (o: number) => v.obras.find((x) => x.id === id(o));
  const equip = (e: number) => v.equipamentos.find((x) => x.resumo.id === id(e));
  const marcar = (e: EquipamentoNoCampo) => {
    v.pendentes.add(e.resumo.id);
    e.resumo.situacao = null;
    e.resumo.proxima = null;
  };
  for (const { mudanca: m } of fila) {
    switch (m.tipo) {
      case 'cliente_novo':
        // F15-R02: o cliente novo leva o contato (o celular antigo mandava só o nome)
        if (!v.clientes.some((c) => c.id === id(m.dados.local_id))) v.clientes.push({ id: m.dados.local_id, nome: m.dados.nome, ...(m.dados.contato ?? {}) });
        v.clientesPendentes.add(m.dados.local_id);
        break;
      case 'cliente_editado': {
        const c = v.clientes.find((x) => x.id === id(m.dados.cliente));
        if (!c) break;
        Object.assign(c, { nome: m.dados.nome, cnpj: null, telefone: null, email: null, cidade: null, uf: null }, m.dados.contato);
        v.clientesPendentes.add(c.id);
        for (const e of v.equipamentos.filter((x) => x.resumo.parceiro_id === c.id)) e.resumo.parceiro_nome = c.nome;
        break;
      }
      case 'obra_nova':
        if (!obra(m.dados.local_id)) v.obras.push({ id: m.dados.local_id, dados: copia(m.dados.obra) });
        v.obrasPendentes.add(m.dados.local_id);
        break;
      case 'equipamento_novo': {
        if (equip(m.dados.local_id)) break;
        const e = m.dados.equipamento;
        const cliente = v.clientes.find((c) => c.id === id(e.cliente))?.nome ?? 'cliente';
        const tipo = d?.tipos.find((t) => t.id === e.tipo_id);
        v.equipamentos.push(equipamentoNovo(m.dados.local_id, e, tipo, cliente));
        v.pendentes.add(m.dados.local_id);
        break;
      }
      case 'ida': {
        const e = equip(m.dados.equipamento);
        const o = obra(m.dados.obra);
        if (!e) break;
        e.resumo.obra_id = o?.id ?? m.dados.obra;
        e.resumo.obra_nome = o?.dados.nome ?? 'obra';
        e.resumo.construtora = o?.dados.construtora ?? null;
        e.resumo.liberacao_inicial = m.dados.liberacao_inicial;
        e.obra = o ? copia(o.dados) : copia(OBRA_VAZIA);
        marcar(e);
        break;
      }
      case 'saida': {
        const e = equip(m.dados.equipamento);
        if (!e) break;
        Object.assign(e.resumo, { obra_id: null, obra_nome: null, construtora: null, liberacao_inicial: null });
        e.obra = null;
        marcar(e);
        break;
      }
      case 'obra_editada': {
        const o = obra(m.dados.obra);
        if (!o) break;
        o.dados = copia(m.dados.dados);
        v.obrasPendentes.add(o.id);
        for (const e of v.equipamentos.filter((x) => x.resumo.obra_id === o.id)) {
          e.obra = copia(o.dados);
          e.resumo.obra_nome = o.dados.nome;
          e.resumo.construtora = o.dados.construtora;
        }
        break;
      }
      case 'equipamento_editado': {
        const e = equip(m.dados.equipamento);
        if (!e) break;
        const { cliente: dono, ...ficha } = m.dados.dados;
        Object.assign(e.dados, ficha);
        e.resumo.identificacao = ficha.identificacao;
        e.resumo.numero_serie = ficha.numero_serie;
        // F15-R04: a troca do dono
        if (dono != null) {
          const c = v.clientes.find((x) => x.id === id(dono));
          e.dados.parceiro_id = c?.id ?? dono;
          e.resumo.parceiro_id = c?.id ?? dono;
          e.resumo.parceiro_nome = c?.nome ?? 'cliente';
        }
        v.pendentes.add(e.resumo.id);
        break;
      }
      default:
        break; // arquivo e inspeção não mudam a ficha
    }
  }
  return v;
}

/** A inspeção deste equipamento vai como mudança (espera a importação) e não direto ao ERP? */
export function inspecaoEspera(equipamentoId: number, fila: MudancaNaFila[], d: DadosCampo | null): boolean {
  const id = resolvedor(d);
  if (id(equipamentoId) < 0) return true;
  return fila.some(({ mudanca: m }) => (m.tipo === 'ida' || m.tipo === 'saida') && id(m.dados.equipamento) === id(equipamentoId));
}

/** O texto da mudança na fila do celular. */
export function descrever(m: MudancaCampo, v: Visao): string {
  const nomeEq = (e: number) => v.equipamentos.find((x) => x.resumo.id === e)?.resumo.identificacao ?? 'equipamento';
  const nomeObra = (o: number) => v.obras.find((x) => x.id === o)?.dados.nome ?? 'obra';
  switch (m.tipo) {
    case 'cliente_novo': return `Cliente novo: ${m.dados.nome}`;
    case 'obra_nova': return `Obra nova: ${m.dados.obra.nome}`;
    case 'equipamento_novo': return `Equipamento novo: ${m.dados.equipamento.identificacao}`;
    case 'ida': return `${nomeEq(m.dados.equipamento)} → ${nomeObra(m.dados.obra)}`;
    case 'saida': return `${nomeEq(m.dados.equipamento)} saiu da obra`;
    case 'obra_editada': return `Correção da obra ${m.dados.dados.nome}`;
    case 'equipamento_editado': return `Correção de ${m.dados.dados.identificacao}`;
    case 'arquivo': return `Arquivo de ${nomeEq(m.dados.equipamento)}: ${m.dados.arquivo.titulo}`;
    case 'inspecao': return `Inspeção de ${nomeEq(m.dados.equipamento)}`;
    // fase 15 (F15-R02 e F15-R05)
    case 'cliente_editado': return `Correção do cliente ${m.dados.nome}`;
    case 'inspecao_corrigida': return `Correção da inspeção de ${nomeEq(m.dados.equipamento)}`;
    // fase 16 (F16-R02 e F16-R03)
    case 'laudo': return `Laudo técnico de ${nomeEq(m.dados.equipamento)}`;
    case 'modelo_novo': return `Modelo de checklist novo: ${m.dados.dados.nome}`;
    case 'modelo_editado': return `Correção do modelo ${m.dados.dados.nome}`;
    case 'tipo_novo': return `Tipo de equipamento novo: ${m.dados.dados.nome}`;
  }
}
