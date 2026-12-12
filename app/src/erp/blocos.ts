// Os blocos da tela Hoje do ERP (fase 19, F19-R01 e F19-R02): um por área, na ordem do menu, com o número que pede
// ação tirado dos mesmos painéis do "Precisa de você" (`hoje.ts`). Sem os dados (carregando ou erro), só os ícones.
// Só regras (os testes ficam em `blocos.test.ts`).
import type { Bloco } from '$lib/ui/Blocos.svelte';
import { moeda } from '$lib/formato';
import type { DadosHoje } from './hoje';

/** "1 vence" / "3 vencem": o texto no singular ou no plural pelo número. */
const pl = (n: number, um: string, varios: string) => (n === 1 ? um : varios);

/** Os blocos do ERP, na ordem do menu. */
export function blocosDoErp(d: DadosHoje | null): Bloco[] {
  const b: Bloco[] = [];
  const p = d?.projetos;
  const atrasados = p?.atrasados.length ?? 0;
  b.push({ iconeApp: 'projetos', nome: 'Projetos', caminho: '/projetos',
    ...(atrasados ? { numero: `${atrasados}`, texto: pl(atrasados, 'atrasado', 'atrasados'), tom: 'perigo' as const }
      : p ? { numero: `${p.em_andamento}`, texto: 'em andamento' } : {}) });
  b.push({ iconeApp: 'clientes', nome: 'Clientes e fornecedores', caminho: '/clientes' });
  b.push({ iconeApp: 'orcamentos', nome: 'Orçamentos', caminho: '/orcamentos', ...(d?.doCrm ? { numero: `${d.doCrm}`, texto: pl(d.doCrm, 'pedido do CRM', 'pedidos do CRM'), tom: 'alerta' as const } : {}) });
  const c = d?.contratos;
  const avisos = (c?.a_renovar ?? 0) + (c?.a_reajustar ?? 0);
  b.push({ iconeApp: 'contratos', nome: 'Contratos', caminho: '/contratos',
    ...(c?.vencidas ? { numero: `${c.vencidas}`, texto: pl(c.vencidas, 'parcela vencida', 'parcelas vencidas'), tom: 'perigo' as const }
      : avisos ? { numero: `${avisos}`, texto: pl(avisos, 'renovação ou reajuste', 'renovações ou reajustes'), tom: 'alerta' as const }
      : c ? { numero: `${c.ativos}`, texto: pl(c.ativos, 'ativo', 'ativos') } : {}) });
  const os = d?.os;
  b.push({ iconeApp: 'ordens', nome: 'Ordens de serviço', caminho: '/os',
    ...(os?.atrasadas ? { numero: `${os.atrasadas}`, texto: pl(os.atrasadas, 'atrasada', 'atrasadas'), tom: 'perigo' as const }
      : os?.hoje ? { numero: `${os.hoje}`, texto: 'para hoje', tom: 'alerta' as const }
      : os ? { numero: `${os.proximos_7}`, texto: 'nos próximos 7 dias' } : {}) });
  const i = d?.inspecoes;
  b.push({ iconeApp: 'equipamentos', nome: 'Equipamentos', caminho: '/equipamentos',
    ...(i?.atrasadas.length ? { numero: `${i.atrasadas.length}`, texto: pl(i.atrasadas.length, 'inspeção atrasada', 'inspeções atrasadas'), tom: 'perigo' as const }
      : i?.proximas.length ? { numero: `${i.proximas.length}`, texto: `${pl(i.proximas.length, 'inspeção vence', 'inspeções vencem')} em ${i.aviso_dias} dias`, tom: 'alerta' as const }
      : i ? { texto: 'inspeções em dia' } : {}) });
  const cno = i?.obras_no_cno.length ?? 0;
  b.push({ iconeApp: 'obras', nome: 'Obras', caminho: '/obras', ...(cno ? { numero: `${cno}`, texto: pl(cno, 'aviso do CNO', 'avisos do CNO'), tom: 'alerta' as const } : {}) });
  const cel = i?.vindos_do_celular ?? 0;
  b.push({ iconeApp: 'celular', nome: 'Vindos do celular', caminho: '/equipamentos/do-celular', ...(cel ? { numero: `${cel}`, texto: 'para importar', tom: 'alerta' as const } : i ? { texto: 'nada para importar' } : {}) });
  b.push({ iconeApp: 'modelos', nome: 'Modelos de checklist', caminho: '/equipamentos/modelos' });
  const doc = d?.documentos;
  b.push({ iconeApp: 'documentos', nome: 'Documentos', caminho: '/documentos',
    ...(doc?.vencidos ? { numero: `${doc.vencidos}`, texto: pl(doc.vencidos, 'vencido', 'vencidos'), tom: 'perigo' as const }
      : doc?.vencendo ? { numero: `${doc.vencendo}`, texto: pl(doc.vencendo, 'vence logo', 'vencem logo'), tom: 'alerta' as const } : {}) });
  const f = d?.financeiro;
  b.push({ iconeApp: 'financeiro', nome: 'Financeiro', caminho: '/financeiro',
    ...(f && Number(f.receber_vencido) > 0 ? { numero: moeda(f.receber_vencido), texto: 'a receber vencido', tom: 'perigo' as const }
      : f?.cobrar_hoje ? { numero: `${f.cobrar_hoje}`, texto: 'para cobrar hoje', tom: 'alerta' as const } : {}) });
  return b;
}
