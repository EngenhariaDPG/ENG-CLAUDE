// As cinco cores de situação dos dois programas (fase 6 do acabamento, F6-R01,
// docs/acabamento/fase-6.md). Toda etiqueta, ponto ou marcador de mapa que diz "em que pé está"
// usa só estas cinco, sempre com o mesmo sentido:
//
// | cor | sentido |
// | --- | --- |
// | cinza | rascunho, parado, arquivado (nada acontecendo) |
// | azul | em andamento |
// | amarelo | atenção (vence logo, espera alguém) |
// | vermelho | atrasado ou deu errado |
// | verde | concluído, deu certo |
//
// As listas de situações (cada uma com a cor de cada estado) ficam nos módulos; o teste
// `situacao.test.ts` lê todas e recusa cor fora destas cinco.

/** Uma das cinco cores de situação. */
export type Cor = 'cinza' | 'azul' | 'amarelo' | 'vermelho' | 'verde';

/** As cinco, na ordem do caminho normal. */
export const CORES: readonly Cor[] = ['cinza', 'azul', 'amarelo', 'vermelho', 'verde'];

/** O que cada cor quer dizer (a legenda dos mapas usa). */
export const SENTIDO: Record<Cor, string> = {
  cinza: 'rascunho ou parado',
  azul: 'em andamento',
  amarelo: 'atenção',
  vermelho: 'atrasado',
  verde: 'concluído',
};

/** As classes da etiqueta (Badge) de cada cor. O azul usa o token `azul`, não o acento: o acento do
 * ERP é índigo, e a situação tem de ter a mesma cor nos dois programas. */
export const CLASSE_ETIQUETA: Record<Cor, string> = {
  cinza: 'bg-superficie-2 text-texto-2 border-borda',
  azul: 'bg-azul-suave text-azul border-azul/20',
  amarelo: 'bg-alerta-suave text-alerta border-alerta/25',
  vermelho: 'bg-perigo-suave text-perigo border-perigo/20',
  verde: 'bg-ok-suave text-ok border-ok/20',
};

/** As classes do ponto (lista, sininho) de cada cor. */
export const CLASSE_PONTO: Record<Cor, string> = {
  cinza: 'bg-texto-3',
  azul: 'bg-azul',
  amarelo: 'bg-alerta',
  vermelho: 'bg-perigo',
  verde: 'bg-ok',
};

/** A cor de cada uma no mapa (o Leaflet pede o código da cor, não a classe). */
export const COR_MAPA: Record<Cor, string> = {
  cinza: '#64748b',
  azul: '#1f8ac0',
  amarelo: '#d97706',
  vermelho: '#dc2626',
  verde: '#16a34a',
};

/** É uma das cinco? */
export const ehCor = (c: string): c is Cor => (CORES as readonly string[]).includes(c);
