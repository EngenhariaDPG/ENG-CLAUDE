// O que as telas do catálogo dividem: os rótulos das unidades e dos tipos, e o modelo pronto
// escolhido na lista (que a tela do serviço novo pega uma vez, ao abrir).

import type { DadosServico, TipoItemCusto, UnidadeServico } from '../gerado/api';

/** Rótulo de cada unidade de cobrança. */
export const UNIDADES: Record<UnidadeServico, string> = {
  servico: 'por serviço', mes: 'por mês', visita: 'por visita', hora: 'por hora',
  metro: 'por metro', metro_quadrado: 'por m²', ponto: 'por ponto', unidade: 'por unidade',
};

/** Rótulo de cada tipo de linha da composição de custo. */
export const TIPOS_CUSTO: Record<TipoItemCusto, string> = {
  hora: 'Horas', deslocamento: 'Deslocamento', material: 'Material', equipamento: 'Equipamento',
  terceiro: 'Terceiro', art: 'Taxa da ART', outro: 'Outro',
};

let modeloEscolhido: DadosServico | null = null;

/** Guarda o modelo pronto escolhido para a tela do serviço novo. */
export function guardarModelo(m: DadosServico) {
  // cópia simples (o modelo pode ser um objeto reativo do Svelte, que não passa pelo structuredClone)
  modeloEscolhido = JSON.parse(JSON.stringify(m));
}

/** Pega (e esquece) o modelo escolhido. */
export function pegarModelo(): DadosServico | null {
  const m = modeloEscolhido;
  modeloEscolhido = null;
  return m;
}
