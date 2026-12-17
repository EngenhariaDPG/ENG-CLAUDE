// O estado comum às telas do JF Obras: a tela aberta, a seleção das obras para a rota e o andamento da base.
import type { EstadoBase, Faixa, Obra, Ordem, Pessoa } from './gerado/api';
import { faixasPadrao, type Tamanho } from './faixas';

/** As telas do programa. */
export type Tela = 'obras' | 'mapa' | 'rotas' | 'config';

/** O estado compartilhado (um objeto só, para as telas lerem e mudarem). */
export const app = $state({
  tela: 'obras' as Tela,
  /** As obras escolhidas para a próxima rota, na ordem da escolha. */
  selecionadas: [] as string[],
  /** A base e a atualização em andamento. */
  base: null as EstadoBase | null,
  /** A rota aberta na tela Rotas (0 = nenhuma). */
  rota: 0,
  /** A obra cujo ponto está sendo acertado no mapa (o próximo clique no mapa é o lugar dela). */
  acertando: null as Obra | null,
  /** A obra para centralizar quando o mapa abrir. */
  focar: null as Obra | null,
  /** O tamanho escolhido (a lista e o mapa usam o mesmo). */
  tamanho: { modo: 'todos' } as Tamanho,
  /** Só pessoa jurídica, só física ou as duas (null). */
  pessoa: null as Pessoa | null,
  /** A ordem da lista. */
  ordem: 'novas' as Ordem,
  /** As faixas de tamanho da configuração. */
  faixas: faixasPadrao() as Faixa[],
  /** Sobe a cada mudança nas obras (as telas recarregam). */
  versao: 0,
});
