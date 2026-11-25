// O núcleo do Eng Campo (fase 8, F8-R04 a F8-R07): o pareamento com o ERP, a cópia dos dados para
// trabalhar sem rede, a fila das inspeções feitas na obra e a sincronia no Wi-Fi do escritório.
//
// Tudo fica no aparelho (`armazem.ts`, IndexedDB). A foto tirada sem rede ganha um id local
// (`local-…`); na sincronia ela sobe para o cofre do ERP (`POST /campo/foto`) e o id é trocado pelo
// SHA-256 antes de mandar a inspeção (`POST /campo/inspecao`, que o ERP aceita uma vez só pelo `uuid`).
// Uma inspeção por equipamento na fila: a próxima começa depois de sincronizar (o checklist e as
// pendências atualizados vêm do ERP).

import type { ComecoInspecao, DadosCampo, EquipamentoNoCampo, FotoInspecao, InspecaoCompleta, NovaInspecao } from '../erp/gerado/api';
import type { ServicoInspecao } from '../erp/ui/inspecao/servico';
import { apagar, gravar, ler, todos } from './armazem';

/** O que o QR do ERP traz. */
export interface Pareamento {
  url: string;
  chave: string;
}

/** Uma inspeção feita no celular, esperando a sincronia. */
export interface NaFila {
  nova: NovaInspecao;
  /** quando foi concluída no celular (ISO) */
  feita_em: string;
  /** o último erro da sincronia (vazio = ainda não tentou ou deu certo) */
  erro?: string | null;
}

/** O estado do Eng Campo na tela. */
export const campo = $state<{ pareamento: Pareamento | null; dados: DadosCampo | null; fila: NaFila[]; sincronizando: boolean; pronto: boolean }>({
  pareamento: null,
  dados: null,
  fila: [],
  sincronizando: false,
  pronto: false,
});

/** Lê o que o aparelho guardou (na abertura do app). */
export async function carregar(): Promise<void> {
  campo.pareamento = (await ler<Pareamento>('estado', 'pareamento')) ?? null;
  campo.dados = (await ler<DadosCampo>('estado', 'dados')) ?? null;
  campo.fila = await todos<NaFila>('fila');
  campo.pronto = true;
}

/** Lê o texto do QR (`{"url": "http://…:8797", "chave": "…"}`); recusa o que não for do ERP. */
export function lerQr(texto: string): Pareamento {
  let p: Partial<Pareamento> = {};
  try {
    p = JSON.parse(texto.trim());
  } catch {
    throw new Error('Este código não é o do Eng ERP (Configurações → Eng Campo)');
  }
  if (!p.url || !/^https?:\/\/[^/]+$/.test(p.url) || !p.chave || p.chave.length < 16) {
    throw new Error('Este código não é o do Eng ERP (Configurações → Eng Campo)');
  }
  return { url: p.url, chave: p.chave };
}

/** Uma chamada ao servidor de campo do ERP, com a chave e um prazo de 20 segundos. */
async function pedir<T>(caminho: string, corpo?: unknown): Promise<T> {
  const p = campo.pareamento;
  if (!p) throw new Error('Pareie com o ERP antes');
  const prazo = new AbortController();
  const relogio = setTimeout(() => prazo.abort(), 20000);
  try {
    const r = await fetch(p.url + caminho, {
      method: corpo === undefined ? 'GET' : 'POST',
      headers: { authorization: `Bearer ${p.chave}`, 'content-type': 'application/json' },
      body: corpo === undefined ? undefined : JSON.stringify(corpo),
      signal: prazo.signal,
    });
    if (r.status === 401) throw new Error('O ERP não reconheceu este celular: leia o código QR de novo');
    if (!r.ok) throw new Error((await r.json().catch(() => null))?.mensagem ?? `O ERP respondeu ${r.status}`);
    return (await r.json()) as T;
  } catch (e) {
    if (e instanceof DOMException && e.name === 'AbortError') throw new Error('O ERP não respondeu: confira o Wi-Fi do escritório');
    if (e instanceof TypeError) throw new Error('Sem conexão com o ERP: confira o Wi-Fi do escritório e se o ERP está aberto');
    throw e;
  } finally {
    clearTimeout(relogio);
  }
}

/** Pareia com o ERP pelo texto do QR e já baixa os dados. */
export async function parear(texto: string): Promise<void> {
  campo.pareamento = lerQr(texto);
  await gravar('estado', 'pareamento', $state.snapshot(campo.pareamento));
  await baixar();
}

/** Baixa os dados do ERP (equipamentos, checklists, pendências, ajustes). */
async function baixar(): Promise<void> {
  const d = await pedir<DadosCampo>('/campo/dados');
  campo.dados = d;
  await gravar('estado', 'dados', d);
}

/** Manda uma inspeção da fila: as fotos locais primeiro (trocando o id pelo SHA-256), depois a inspeção. */
async function enviar(f: NaFila): Promise<void> {
  const trocar = async (fotos: FotoInspecao[]) => {
    const saida: FotoInspecao[] = [];
    for (const foto of fotos) {
      if (!foto.sha256.startsWith('local-')) {
        saida.push(foto);
        continue;
      }
      const conteudo = await ler<string>('fotos', foto.sha256);
      if (!conteudo) continue; // a foto sumiu do aparelho: a inspeção vai sem ela
      saida.push(await pedir<FotoInspecao>('/campo/foto', { nome: 'foto.jpg', conteudo }));
    }
    return saida;
  };
  // uma cópia simples (a fila na tela é reativa; o structuredClone não copia o proxy do Svelte)
  const nova: NovaInspecao = $state.snapshot(f.nova) as NovaInspecao;
  for (const i of nova.itens) i.fotos = await trocar(i.fotos);
  for (const p of nova.pendencias) p.fotos = await trocar(p.fotos);
  await pedir('/campo/inspecao', nova);
  await apagar('fila', nova.uuid);
  for (const id of [...f.nova.itens.flatMap((i) => i.fotos), ...f.nova.pendencias.flatMap((p) => p.fotos)].map((x) => x.sha256)) {
    if (id.startsWith('local-')) await apagar('fotos', id);
  }
}

/** A sincronia no Wi-Fi: manda a fila (cada uma por vez; a que falha fica com o erro) e baixa os dados. */
export async function sincronizar(): Promise<{ enviadas: number; falharam: number }> {
  campo.sincronizando = true;
  let [enviadas, falharam] = [0, 0];
  try {
    for (const f of [...campo.fila]) {
      try {
        await enviar(f);
        enviadas++;
      } catch (e) {
        falharam++;
        f.erro = e instanceof Error ? e.message : String(e);
        await gravar('fila', f.nova.uuid, $state.snapshot(f));
      }
    }
    campo.fila = await todos<NaFila>('fila');
    await baixar();
    return { enviadas, falharam };
  } finally {
    campo.sincronizando = false;
  }
}

/** O equipamento na cópia do aparelho. */
export const equipamento = (id: number): EquipamentoNoCampo | undefined => campo.dados?.equipamentos.find((e) => e.resumo.id === id);

/** Um id local de foto: `local-` e 32 letras hex sorteadas. */
function idLocal(): string {
  const b = new Uint8Array(16);
  crypto.getRandomValues(b);
  return 'local-' + [...b].map((x) => x.toString(16).padStart(2, '0')).join('');
}

/** A tela da inspeção no celular: tudo no aparelho, sem rede. */
export const servicoDoCampo: ServicoInspecao = {
  async comecar(id: number): Promise<ComecoInspecao> {
    const e = equipamento(id);
    if (!e) throw new Error('Equipamento fora da cópia do celular: sincronize no escritório');
    if (campo.fila.some((f) => f.nova.equipamento_id === id)) {
      throw new Error('A última inspeção deste equipamento ainda não foi para o ERP: sincronize antes de começar outra');
    }
    return { equipamento: e.resumo, checklist: e.checklist, pendencias: e.pendencias };
  },
  async guardarFoto(_nome: string, conteudo: string): Promise<FotoInspecao> {
    const id = idLocal();
    await gravar('fotos', id, conteudo);
    return { sha256: id, extensao: 'jpg' };
  },
  async verFoto(f: FotoInspecao): Promise<string> {
    const c = await ler<string>('fotos', f.sha256);
    if (!c) throw new Error('Foto fora do aparelho');
    return c;
  },
  async registrar(nova: NovaInspecao): Promise<InspecaoCompleta> {
    const f: NaFila = { nova, feita_em: new Date().toISOString(), erro: null };
    await gravar('fila', nova.uuid, $state.snapshot(f));
    campo.fila = await todos<NaFila>('fila');
    // o resumo que a tela mostra até a sincronia (o código de verdade vem do ERP)
    return { resumo: { codigo: 'a enviar', data: nova.data } } as unknown as InspecaoCompleta;
  },
};
