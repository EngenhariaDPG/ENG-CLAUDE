// O Eng ERP visto do Eng CRM (2.44, fase 5 do acabamento, docs/acabamento/fase-5.md): saber se a
// integração está ligada (o ERP é o dono do catálogo e do preço) e abrir o ERP na tela certa.
import { chamar, executar } from '$lib/api';

/** A integração com o Eng ERP está ligada? (falha ao perguntar conta como desligada) */
export async function erpLigado(): Promise<boolean> {
  try {
    return (await chamar('integracao_ver', {})).config.ativo;
  } catch {
    return false;
  }
}

/** Abre o Eng ERP numa tela: a ficha do cliente, um contrato ou o catálogo (F5-R07). */
export const abrirNoErp = (rota: string) => executar('erp_abrir', { rota }, 'Abrindo o Eng ERP');

/** A ficha do cliente no Eng ERP, pelo id da empresa aqui. */
export const fichaNoErp = (empresaId: number) => `/clientes/do-crm/${empresaId}`;
