// A tela de abertura dos dois programas (fase 7 do acabamento, F7-R07, docs/acabamento/fase-7.md):
// o mesmo componente (`ui/Abertura.svelte`) e o mesmo texto para cada etapa; só o nome, a marca e a
// cor mudam, porque a identidade de cada produto não muda (ADR 0011 e ADR 0040).
//
// As etapas do banco ("Preparando o banco de dados pela primeira vez…", "Ligando o banco de dados…")
// vêm do servidor, que é o mesmo código nos dois (`crates/sistema/src/servidor_postgres.rs`).

/** Os dois programas que abrem com esta tela. */
export type Programa = 'crm' | 'erp';

/** O nome, o que faz, a marca e a cor de cada programa na abertura. */
export const ABERTURA: Record<Programa, { nome: string; subtitulo: string; icone: string; cor: string }> = {
  crm: { nome: 'Eng CRM', subtitulo: 'Clientes · Funil · Propostas', icone: '/icone.svg', cor: '#2fa4d9' },
  erp: { nome: 'Eng ERP', subtitulo: 'Orçamentos · Contratos · Ordens de serviço', icone: '/icone-erp.svg', cor: '#8b98ff' },
};

/** A linha de baixo da abertura, igual nos dois. */
export const DETALHE_DA_ABERTURA = 'O banco de dados roda neste computador e liga junto com o programa.';

/** A etapa em que a abertura está: antes da resposta do servidor, "Ligando o Eng CRM…"; depois, a
 * etapa que o servidor manda (ou "Ligando o banco de dados…" enquanto ele não manda nenhuma). */
export function etapaDaAbertura(programa: Programa, status: { etapa?: string | null } | null): string {
  if (!status) return `Ligando o ${ABERTURA[programa].nome}…`;
  return status.etapa || 'Ligando o banco de dados…';
}
