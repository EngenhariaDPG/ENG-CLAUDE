// O núcleo do Eng Campo (fase 8, F8-R04 a F8-R07 e, desde a 1.1, F8-R11 a F8-R14): o pareamento com o ERP,
// a cópia dos dados para trabalhar sem rede, a fila das inspeções e das mudanças feitas na rua, os arquivos
// dos equipamentos e a sincronia no Wi-Fi do escritório.
//
// Tudo fica no aparelho (`armazem.ts`, IndexedDB). A foto tirada sem rede ganha um id local (`local-…`); na
// sincronia ela sobe para o cofre do ERP (`POST /campo/foto`) e o id é trocado pelo SHA-256. O arquivo
// anexado no celular sobe do mesmo jeito (`POST /campo/arquivo`).
//
// As mudanças (obra e equipamento novos, ida para obra, saída, correções, anexos) vão para o ERP na
// sincronia (`POST /campo/mudancas`) e lá esperam o RT aceitar (a lista "Vindos do celular", F8-R13). Até o
// ERP dizer que aceitou ou recusou (`dados.mudancas`), o celular continua mostrando a ficha com a mudança
// (`visao.ts`). A inspeção de um equipamento novo, ou que mudou de obra, vai junto como mudança.
// Uma inspeção por equipamento na fila: a próxima começa depois de sincronizar.
//
// Fase 13 (F13-R01 a F13-R03): o Denys pode começar sem o computador (`comecarSemComputador`). A cópia fica só no
// celular, com os modelos prontos como tipos (`prontos.ts`); tudo o que ele faz vira mudança na fila. Ao parear, o
// celular sincroniza sozinho. A cópia guardada no aparelho é a do ERP (ou a local); os prontos entram ao ler.
//
// Fase 15 (F15-R02 a F15-R05): o cadastro novo que ainda não foi enviado é corrigido na própria fila
// (`corrigirNaFila`); o que já foi vira uma mudança de correção. A inspeção da fila é trocada pela corrigida; a do
// ERP vira a mudança `inspecao_corrigida` (`salvarCorrecao`), com as fotos novas subindo na sincronia.
//
// Fase 16 (F16-R01): o histórico de cada equipamento vem na cópia; o PDF de cada inspeção ou laudo desce do ERP na
// primeira vez que o Denys abre (`documentoDoHistorico`) e fica guardado para abrir sem internet.
//
// Fase 32 (F32-R01 a F32-R03): o computador formatado. "Enviar tudo para um computador novo" (`reenviarTudo`) manda de
// novo as mudanças já marcadas como enviadas; a cópia de segurança (`copiaDeSeguranca`) junta tudo num arquivo; a
// sincronia guarda a cópia anterior (`dados-anterior`) quando a nova traria menos cadastros (`recuperacao.ts`).

import type {
  ArquivoNoCampo, ComecoInspecao, DadosCampo, EquipamentoNoCampo, FotoInspecao, InspecaoCompleta, MudancaCampo, NovaInspecao,
} from '../erp/gerado/api';
import type { ServicoInspecao } from '../erp/ui/inspecao/servico';
import { apagar, chaves, entradas, gravar, ler, todos, type Loja } from './armazem';
import { correcaoNaFila, type InspecaoNaLista } from './inspecoes';
import { comLocais } from './modelos';
import { comProntos, dadosLocais, type Inicio } from './prontos';
import { anteriorAGuardar, citaOComputadorAntigo, montarCopia, nomeDaCopia, paraReenviar, type CopiaDeSeguranca } from './recuperacao';
import { agoraLocal, inspecaoEspera, montarVisao, resolvedor, resolvidas, type MudancaNaFila, type Visao } from './visao';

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

/** Um arquivo guardado no celular (baixado do ERP ou anexado aqui). */
export interface ArquivoGuardado {
  nome: string;
  /** o tipo (application/pdf, image/jpeg…) */
  tipo: string;
  /** o conteúdo em base64 (sem o prefixo `data:`) */
  conteudo: string;
}

/** O estado do Eng Campo na tela. */
export const campo = $state<{
  pareamento: Pareamento | null; dados: DadosCampo | null; fila: NaFila[]; mudancas: MudancaNaFila[];
  /** as chaves dos arquivos guardados (`rev-…` e `anexo-…`) */
  arquivos: string[]; sincronizando: boolean; pronto: boolean;
}>({ pareamento: null, dados: null, fila: [], mudancas: [], arquivos: [], sincronizando: false, pronto: false });

/**
 * A cópia guardada (a do ERP ou a local, sem os prontos). `campo.dados` é ela com os modelos prontos (F13-R02) e os
 * modelos e tipos do celular (F16-R03) por cima: refeita a cada mudança na fila (`refazer`).
 */
let base: DadosCampo | null = null;
function refazer() {
  campo.dados = base ? comLocais(comProntos(base), campo.mudancas) : null;
}

/** A cópia do ERP com as mudanças do celular por cima (chame dentro de `$derived` nas telas). */
export const visao = (): Visao => montarVisao(campo.dados, campo.mudancas);

/** Lê o que o aparelho guardou (na abertura do app). */
export async function carregar(): Promise<void> {
  campo.pareamento = (await ler<Pareamento>('estado', 'pareamento')) ?? null;
  base = (await ler<DadosCampo>('estado', 'dados')) ?? null;
  campo.fila = await todos<NaFila>('fila');
  campo.mudancas = ordenar(await todos<MudancaNaFila>('mudancas'));
  refazer();
  campo.arquivos = await chaves('arquivos');
  campo.pronto = true;
}

/** As mudanças na ordem em que o RT fez. */
const ordenar = (l: MudancaNaFila[]) => [...l].sort((a, b) => a.feita_em.localeCompare(b.feita_em));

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

/** Uma chamada ao servidor de campo do ERP, com a chave e um prazo (20 s; 120 s para arquivos). */
async function pedir<T>(caminho: string, corpo?: unknown, prazoMs = 20000): Promise<T> {
  const p = campo.pareamento;
  if (!p) throw new Error('Pareie com o ERP antes');
  const prazo = new AbortController();
  const relogio = setTimeout(() => prazo.abort(), prazoMs);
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

/** O que o celular fez antes de parear e ainda não foi para o ERP (as inspeções e as mudanças). */
export const aEnviar = () => campo.fila.length + campo.mudancas.filter((m) => !m.enviada).length;

/**
 * Pareia com o ERP pelo texto do QR e já baixa os dados. Sem chegar ao ERP, o celular fica como estava (o pareamento
 * anterior ou o modo sem computador). Com algo a enviar (`aEnviar`), a tela sincroniza logo depois (F13-R03).
 */
export async function parear(texto: string): Promise<void> {
  const p = lerQr(texto);
  const antes = campo.pareamento;
  campo.pareamento = p;
  try {
    await baixar();
  } catch (e) {
    campo.pareamento = antes;
    throw e;
  }
  await gravar('estado', 'pareamento', p);
}

/** Começa sem o computador (F13-R01): a cópia local, com a empresa, o RT e o CREA para o relatório em PDF. */
export async function comecarSemComputador(i: Inicio): Promise<void> {
  const d = dadosLocais(i);
  await gravar('estado', 'dados', d);
  base = d;
  refazer();
}

/**
 * Baixa os dados do ERP e apaga da fila as mudanças que o ERP já aceitou ou recusou. Devolve as recusadas
 * (a tela avisa) e quantos arquivos não baixaram.
 */
async function baixar(): Promise<{ recusadas: MudancaNaFila[]; arquivosComErro: number }> {
  const d = await pedir<DadosCampo>('/campo/dados');
  // F32-R03: um ERP vazio (o computador formatado) ou outro não apaga a cópia de agora sem deixar a anterior guardada
  const anterior = anteriorAGuardar(base, d, await ler<DadosCampo>('estado', 'dados-anterior'));
  if (anterior) await gravar('estado', 'dados-anterior', anterior);
  base = d;
  await gravar('estado', 'dados', d);
  const { aceitas, recusadas } = resolvidas(d, campo.mudancas);
  for (const m of [...aceitas, ...recusadas]) await apagar('mudancas', m.uuid);
  campo.mudancas = ordenar(await todos<MudancaNaFila>('mudancas'));
  refazer();
  // o anexo do celular sai quando a mudança dele sai (o ERP aceitou: o arquivo volta como `rev-…`)
  const anexos = new Set(campo.mudancas.map((m) => m.anexo).filter(Boolean));
  for (const chave of await chaves('arquivos')) if (chave.startsWith('anexo-') && !anexos.has(chave)) await apagar('arquivos', chave);
  // o PDF do histórico (F16-R01) sai quando a revisão sai do histórico (a inspeção corrigida ganha outra)
  const docs = new Set((d.historico ?? []).map((h) => `doc-${h.revisao_id}`));
  for (const chave of await chaves('arquivos')) if (chave.startsWith('doc-') && !docs.has(chave)) await apagar('arquivos', chave);
  const pedidosComErro = await baixarPedidos(docs);
  return { recusadas, arquivosComErro: (await baixarArquivos(d.arquivos)) + pedidosComErro };
}

/** Os PDFs do histórico que o Denys tentou abrir fora do escritório (F16-R01 passo 4): descem na sincronia. */
async function baixarPedidos(noHistorico: Set<string>): Promise<number> {
  const pedidos = (await ler<number[]>('estado', 'docs-pedidos')) ?? [];
  const faltam: number[] = [];
  for (const r of pedidos) {
    if (!noHistorico.has(`doc-${r}`)) continue; // a revisão saiu do histórico: não baixa mais
    try {
      await documentoDoHistorico(r);
    } catch {
      faltam.push(r); // tenta de novo na próxima sincronia
    }
  }
  await gravar('estado', 'docs-pedidos', faltam);
  return faltam.length;
}

/**
 * O PDF de uma inspeção ou de um laudo do histórico (F16-R01). Não desce na sincronia (seriam todos os PDFs de
 * todos os equipamentos): baixa do ERP na primeira vez que o Denys abre e fica guardado como `doc-<revisão>`, para
 * abrir depois sem internet. Fora do Wi-Fi do escritório, na primeira vez, avisa.
 */
export async function documentoDoHistorico(revisao: number): Promise<ArquivoGuardado> {
  const chave = `doc-${revisao}`;
  const guardado = await ler<ArquivoGuardado>('arquivos', chave);
  if (guardado) return guardado;
  if (!campo.pareamento) throw new Error('O PDF fica no ERP: pareie o celular para abrir');
  let c: ArquivoGuardado;
  try {
    c = await pedir<ArquivoGuardado>(`/campo/arquivo/${revisao}`, undefined, 120000);
  } catch {
    // fora do escritório: anota o pedido e o PDF desce na próxima sincronia
    const pedidos = (await ler<number[]>('estado', 'docs-pedidos')) ?? [];
    if (!pedidos.includes(revisao)) await gravar('estado', 'docs-pedidos', [...pedidos, revisao]);
    throw new Error('O PDF ainda não está no celular: abre na próxima sincronia, no Wi-Fi do escritório');
  }
  const doc = { nome: c.nome, tipo: c.tipo, conteudo: c.conteudo };
  await gravar('arquivos', chave, doc);
  campo.arquivos = [...campo.arquivos, chave];
  return doc;
}

/** Baixa os arquivos dos equipamentos que ainda não estão no celular e apaga os que saíram do ERP. */
async function baixarArquivos(lista: ArquivoNoCampo[]): Promise<number> {
  const querer = new Set(lista.map((a) => `rev-${a.revisao_id}`));
  let comErro = 0;
  for (const chave of campo.arquivos) if (chave.startsWith('rev-') && !querer.has(chave)) await apagar('arquivos', chave);
  const ja = new Set(await chaves('arquivos'));
  for (const a of lista) {
    const chave = `rev-${a.revisao_id}`;
    if (ja.has(chave)) continue;
    try {
      const c = await pedir<ArquivoGuardado>(`/campo/arquivo/${a.revisao_id}`, undefined, 120000);
      await gravar('arquivos', chave, { nome: c.nome, tipo: c.tipo, conteudo: c.conteudo });
    } catch {
      comErro++; // tenta de novo na próxima sincronia
    }
  }
  campo.arquivos = await chaves('arquivos');
  return comErro;
}

/** Um arquivo guardado no celular. */
export const lerArquivo = (chave: string) => ler<ArquivoGuardado>('arquivos', chave);

/** Guarda uma mudança feita no celular (F8-R11, F8-R12): vai para o ERP na próxima sincronia. */
export async function mudar(mudanca: MudancaCampo, anexo?: string): Promise<void> {
  const m: MudancaNaFila = { uuid: crypto.randomUUID(), feita_em: agoraLocal(), mudanca, enviada: false, erro: null, anexo };
  await gravar('mudancas', m.uuid, $state.snapshot(m));
  campo.mudancas = ordenar([...campo.mudancas, m]);
  refazer();
}

/**
 * Corrige na fila o cadastro novo que ainda não foi para o ERP (F15-R02 a F15-R04): a mudança `uuid` passa a ser
 * `mudanca` (o mesmo tipo e o mesmo id provisório). Devolve falso se ela já foi enviada (aí vale uma correção).
 */
export async function corrigirNaFila(uuid: string, mudanca: MudancaCampo): Promise<boolean> {
  const m = campo.mudancas.find((x) => x.uuid === uuid);
  if (!m || m.enviada || m.mudanca.tipo !== mudanca.tipo) return false;
  m.mudanca = mudanca;
  await gravar('mudancas', m.uuid, $state.snapshot(m));
  campo.mudancas = ordenar(await todos<MudancaNaFila>('mudancas'));
  refazer();
  return true;
}

/** A mudança da fila que criou a coisa nova `local_id` (cliente, obra ou equipamento), se ainda não foi enviada. */
export function novaNaFila(localId: number): MudancaNaFila | undefined {
  return campo.mudancas.find((m) => !m.enviada && 'local_id' in m.mudanca.dados && m.mudanca.dados.local_id === localId);
}

/**
 * Guarda a correção da inspeção (F15-R05): a da fila é trocada; a do ERP (ou a que já foi como mudança) vira a
 * mudança `inspecao_corrigida`, e a correção que ainda não foi enviada é trocada pela nova.
 */
export async function salvarCorrecao(i: InspecaoNaLista, nova: NovaInspecao): Promise<void> {
  if (i.origem === 'fila') {
    const f = campo.fila.find((x) => x.nova.uuid === i.uuid);
    await gravar('fila', i.uuid, $state.snapshot({ nova, feita_em: f?.feita_em ?? new Date().toISOString(), erro: null }));
    campo.fila = await todos<NaFila>('fila');
    return;
  }
  const mudanca: MudancaCampo = { tipo: 'inspecao_corrigida', dados: { equipamento: i.equipamento_id, inspecao: nova } };
  const ja = correcaoNaFila(i.uuid, campo.mudancas);
  if (ja && (await corrigirNaFila(ja.uuid, mudanca))) return;
  await mudar(mudanca);
}

/** Anexa um arquivo ao equipamento (F8-R14 passo 5): guarda no celular e cria a mudança `arquivo`. */
export async function anexar(equipamento: number, tipo: string, titulo: string, nome: string, tipoMime: string, conteudo: string) {
  const chave = `anexo-${crypto.randomUUID()}`;
  await gravar('arquivos', chave, { nome, tipo: tipoMime, conteudo });
  campo.arquivos = [...campo.arquivos, chave];
  // o SHA-256 de verdade vem do ERP na sincronia; até lá, a chave local (o anexo fica no celular até o ERP aceitar)
  await mudar({ tipo: 'arquivo', dados: { equipamento, arquivo: { tipo, titulo, nome_arquivo: nome, sha256: chave, extensao: '' } } }, chave);
}

/** Troca os ids locais das fotos pelo SHA-256 do cofre do ERP (a foto sobe agora). */
async function subirFotos(fotos: FotoInspecao[]): Promise<FotoInspecao[]> {
  const saida: FotoInspecao[] = [];
  for (const foto of fotos) {
    if (!foto.sha256.startsWith('local-')) {
      saida.push(foto);
      continue;
    }
    const conteudo = await ler<string>('fotos', foto.sha256);
    if (!conteudo) continue; // a foto sumiu do aparelho: a inspeção vai sem ela
    // a assinatura é PNG (F11-R05); a foto da câmera, JPEG
    const nome = conteudo.startsWith('data:image/png') ? 'assinatura.png' : 'foto.jpg';
    saida.push(await pedir<FotoInspecao>('/campo/foto', { nome, conteudo }));
  }
  return saida;
}

/** A inspeção (da fila ou de uma correção) com as fotos já no cofre do ERP. */
async function comFotosNoErp(f: { nova: NovaInspecao }): Promise<NovaInspecao> {
  // uma cópia simples (a fila na tela é reativa; o structuredClone não copia o proxy do Svelte)
  const nova = $state.snapshot(f.nova) as NovaInspecao;
  for (const i of nova.itens) i.fotos = await subirFotos(i.fotos);
  for (const p of nova.pendencias) p.fotos = await subirFotos(p.fotos);
  // F14-R02: as fotos das pendências fora do checklist sobem também
  for (const p of nova.fora_do_checklist ?? []) p.fotos = await subirFotos(p.fotos ?? []);
  // F11-R05: o desenho de cada assinatura sobe como as fotos (o que sumiu do aparelho fica de fora)
  const assinaturas = [];
  for (const a of nova.assinaturas ?? []) {
    const [imagem] = await subirFotos([a.imagem]);
    if (imagem) assinaturas.push({ ...a, imagem });
  }
  nova.assinaturas = assinaturas;
  return nova;
}

/** Apaga do celular a inspeção que o ERP já recebeu, com as fotos locais dela. */
async function tirarDaFila(f: NaFila): Promise<void> {
  await apagar('fila', f.nova.uuid);
  const locais = [...f.nova.itens.flatMap((i) => i.fotos), ...f.nova.pendencias.flatMap((p) => p.fotos),
    ...(f.nova.fora_do_checklist ?? []).flatMap((p) => p.fotos ?? []), ...(f.nova.assinaturas ?? []).map((a) => a.imagem)];
  for (const id of locais.map((x) => x.sha256)) {
    if (id.startsWith('local-')) await apagar('fotos', id);
  }
}

/** O anexo local sobe para o cofre e a mudança passa a citar o SHA-256 de lá. */
async function subirAnexo(m: MudancaNaFila): Promise<void> {
  if (m.mudanca.tipo !== 'arquivo' || !m.mudanca.dados.arquivo.sha256.startsWith('anexo-')) return;
  const a = m.mudanca.dados.arquivo;
  const local = await ler<ArquivoGuardado>('arquivos', a.sha256);
  if (!local) throw new Error(`O arquivo ${a.nome_arquivo} sumiu do celular`);
  const g = await pedir<{ sha256: string; extensao: string }>('/campo/arquivo', { nome: a.nome_arquivo, conteudo: local.conteudo }, 120000);
  a.sha256 = g.sha256;
  a.extensao = g.extensao;
  await gravar('mudancas', m.uuid, $state.snapshot(m));
}

/** Manda ao ERP as mudanças que ainda não foram (com as inspeções que esperam junto). */
async function enviarMudancas(): Promise<number> {
  const lote: MudancaNaFila[] = [];
  for (const m of campo.mudancas.filter((x) => !x.enviada)) {
    await subirAnexo(m);
    // F15-R05: a inspeção corrigida leva as fotos novas para o cofre antes
    if (m.mudanca.tipo === 'inspecao_corrigida') {
      m.mudanca.dados.inspecao = await comFotosNoErp({ nova: m.mudanca.dados.inspecao });
      await gravar('mudancas', m.uuid, $state.snapshot(m));
    }
    lote.push(m);
  }
  // a inspeção do equipamento novo (ou que mudou de obra) vai como mudança, depois das mudanças dele
  const comoMudanca = campo.fila.filter((f) => inspecaoEspera(f.nova.equipamento_id, campo.mudancas, campo.dados));
  const inspecoes: MudancaNaFila[] = [];
  for (const f of comoMudanca) {
    const nova = await comFotosNoErp(f);
    inspecoes.push({ uuid: `inspecao-${nova.uuid}`, feita_em: f.feita_em.slice(0, 19), enviada: false,
      mudanca: { tipo: 'inspecao', dados: { equipamento: nova.equipamento_id, inspecao: nova } } });
  }
  const todas = [...lote, ...inspecoes];
  if (!todas.length) return 0;
  await pedir('/campo/mudancas', todas.map(({ uuid, feita_em, mudanca }) => ({ uuid, feita_em, mudanca: $state.snapshot(mudanca) })));
  for (const m of todas) {
    m.enviada = true;
    await gravar('mudancas', m.uuid, $state.snapshot(m));
  }
  for (const f of comoMudanca) await tirarDaFila(f);
  return todas.length;
}

/** O resultado da sincronia, para o aviso na tela. */
export interface ResultadoSincronia {
  enviadas: number;
  falharam: number;
  mudancas: number;
  recusadas: MudancaNaFila[];
  arquivosComErro: number;
}

/**
 * A sincronia no Wi-Fi: as mudanças (com as inspeções que dependem delas), depois as inspeções diretas (cada
 * uma por vez; a que falha fica com o erro), e baixa os dados de novo.
 */
export async function sincronizar(): Promise<ResultadoSincronia> {
  campo.sincronizando = true;
  let [enviadas, falharam] = [0, 0];
  try {
    const mudancas = await enviarMudancas();
    campo.fila = await todos<NaFila>('fila');
    for (const f of [...campo.fila]) {
      try {
        await pedir('/campo/inspecao', await comFotosNoErp(f));
        await tirarDaFila(f);
        enviadas++;
      } catch (e) {
        falharam++;
        f.erro = e instanceof Error ? e.message : String(e);
        await gravar('fila', f.nova.uuid, $state.snapshot(f));
      }
    }
    campo.fila = await todos<NaFila>('fila');
    const r = await baixar();
    return { enviadas, falharam, mudancas, ...r };
  } finally {
    campo.sincronizando = false;
  }
}

/** O equipamento na visão do celular (a cópia do ERP com as mudanças por cima). */
export function equipamento(id: number): EquipamentoNoCampo | undefined {
  // o id provisório de um equipamento que o ERP já aceitou vira o id do ERP
  const certo = resolvedor(campo.dados)(id);
  return visao().equipamentos.find((e) => e.resumo.id === certo);
}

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
    if (!e.resumo.obra_id) throw new Error('O equipamento não está em nenhuma obra: leve-o a uma obra antes');
    if (campo.fila.some((f) => f.nova.equipamento_id === id)) {
      throw new Error('A última inspeção deste equipamento ainda não foi para o ERP: sincronize antes de começar outra');
    }
    // F11-R05: o modelo do tipo (as assinaturas pedidas e o id, que vai na inspeção)
    const m = campo.dados?.modelos?.find((x) => x.id === e.tipo.modelo_id);
    const modelo = m ? { id: m.id, nome: m.dados.nome, assinaturas: m.dados.assinaturas } : null;
    return { equipamento: e.resumo, checklist: e.checklist, pendencias: e.pendencias, modelo };
  },
  async guardarFoto(_nome: string, conteudo: string): Promise<FotoInspecao> {
    const id = idLocal();
    await gravar('fotos', id, conteudo);
    return { sha256: id, extensao: conteudo.startsWith('data:image/png') ? 'png' : 'jpg' };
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

/**
 * [F32-R01] "Enviar tudo para um computador novo": as mudanças já marcadas como enviadas (o computador antigo
 * recebeu, mas ele se foi) voltam a não enviadas e a sincronia manda tudo ao ERP pareado agora. No ERP, o Denys
 * aceita em Equipamentos → Vindos do celular. Pareie com o ERP novo antes.
 */
export async function reenviarTudo(): Promise<ResultadoSincronia> {
  if (!campo.pareamento) throw new Error('Pareie com o Eng ERP do computador novo antes (Ajustes → Parear de novo)');
  for (const m of campo.mudancas) {
    const r = paraReenviar($state.snapshot(m) as MudancaNaFila);
    // a que cita um cadastro que só o computador antigo tinha fica no celular, com o motivo (não vai errado)
    const antigos = citaOComputadorAntigo(r, campo.dados);
    if (antigos.length) {
      r.enviada = true;
      r.erro = `Não foi: cita ${antigos.join(', ')} do computador antigo. Refaça no celular depois que o ERP novo tiver o cadastro.`;
    }
    await gravar('mudancas', r.uuid, r);
  }
  campo.mudancas = ordenar(await todos<MudancaNaFila>('mudancas'));
  refazer();
  return sincronizar();
}

/** [F32-R02] A cópia de segurança de tudo o que o celular guarda (sem a chave do pareamento) e o nome do arquivo. */
export async function copiaDeSeguranca(app: string): Promise<{ nome: string; copia: CopiaDeSeguranca }> {
  const nomes: Loja[] = ['estado', 'fila', 'mudancas', 'fotos', 'arquivos'];
  const lojas = Object.fromEntries(await Promise.all(nomes.map(async (l) => [l, await entradas(l)] as const))) as Record<Loja, [string, unknown][]>;
  const agora = new Date();
  return { nome: nomeDaCopia(agora), copia: montarCopia(lojas, agora.toISOString(), app) };
}
