// Os blocos da tela Hoje do Eng CRM (fase 19, F19-R01 e F19-R02): um por área, na ordem do menu, com o número que
// pede ação tirado dos mesmos painéis do "Precisa de você" (`hoje.ts`). Sem os dados, só os ícones.
// Só regras (os testes ficam em `blocos.test.ts`).
import type { Bloco } from '$lib/ui/Blocos.svelte';
import { moedaCurta } from '$lib/formato';
import { propostasSemRetorno, type DadosHojeCrm } from './hoje';

/** "1 vence" / "3 vencem": o texto no singular ou no plural pelo número. */
const pl = (n: number, um: string, varios: string) => (n === 1 ? um : varios);

/** Os blocos do CRM, na ordem do menu. */
export function blocosDoCrm(d: DadosHojeCrm | null): Bloco[] {
  const h = d?.hoje;
  const b: Bloco[] = [];
  b.push({ iconeApp: 'empresas', nome: 'Empresas', caminho: '/empresas' });
  const atrasados = h?.followups.length ?? 0;
  b.push({ iconeApp: 'funil', nome: 'Funil', caminho: '/funil',
    ...(atrasados ? { numero: `${atrasados}`, texto: pl(atrasados, 'retorno vencido', 'retornos vencidos'), tom: 'perigo' as const }
      : h ? { numero: `${h.totais.oportunidades_abertas}`, texto: `abertas · ${moedaCurta(h.totais.funil_aberto)}` } : {}) });
  const e = d?.entradas;
  b.push({ iconeApp: 'entradas', nome: 'Entradas', caminho: '/entradas',
    ...(e?.sem_resposta ? { numero: `${e.sem_resposta}`, texto: 'sem resposta', tom: e.atrasados ? 'perigo' as const : 'alerta' as const } : e ? { texto: 'todos respondidos' } : {}) });
  const sem = d ? propostasSemRetorno(d).length : 0;
  b.push({ iconeApp: 'propostas', nome: 'Propostas', caminho: '/propostas',
    ...(sem ? { numero: `${sem}`, texto: pl(sem, 'sem retorno há 7 dias', 'sem retorno há 7 dias'), tom: 'alerta' as const } : d ? { numero: `${d.enviadas.length}`, texto: pl(d.enviadas.length, 'enviada', 'enviadas') } : {}) });
  const c = d?.carteira.resumo;
  b.push({ iconeApp: 'carteira', nome: 'Carteira', caminho: '/carteira',
    ...(c?.vencidos ? { numero: `${c.vencidos}`, texto: pl(c.vencidos, 'serviço vencido', 'serviços vencidos'), tom: 'perigo' as const }
      : c?.vencendo ? { numero: `${c.vencendo}`, texto: 'vencem em 90 dias', tom: 'alerta' as const }
      : c ? { numero: `${c.clientes}`, texto: pl(c.clientes, 'cliente', 'clientes') } : {}) });
  b.push({ iconeApp: 'parceiros', nome: 'Parceiros', caminho: '/parceiros' });
  b.push({ iconeApp: 'campanhas', nome: 'Campanhas', caminho: '/campanhas' });
  b.push({ iconeApp: 'licitacoes', nome: 'Licitações', caminho: '/licitacoes' });
  const cno = h?.obras_cno_novas ?? 0;
  b.push({ iconeApp: 'obras', nome: 'Obras do CNO', caminho: '/obras-cno', ...(cno ? { numero: `${cno}`, texto: pl(cno, 'obra nova', 'obras novas'), tom: 'alerta' as const } : {}) });
  b.push({ iconeApp: 'raio_x', nome: 'Raio-X de negócios', caminho: '/radar' });
  const mails = h?.emails_pendentes.length ?? 0;
  b.push({ iconeApp: 'email', nome: 'E-mail', caminho: '/email', ...(mails ? { numero: `${mails}`, texto: pl(mails, 'resposta para ler', 'respostas para ler'), tom: 'alerta' as const } : {}) });
  b.push({ iconeApp: 'resultados', nome: 'Resultados', caminho: '/vendas' });
  return b;
}
