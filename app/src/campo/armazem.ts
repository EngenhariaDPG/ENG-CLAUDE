// O armazém do Eng Campo no aparelho (fase 8, F8-R07): o IndexedDB do WebView, que guarda o pareamento,
// a cópia dos dados do ERP, a fila de inspeções feitas sem rede e as fotos (o localStorage é pequeno
// para fotos). Uma "loja" por assunto, chave → valor. No Android, o IndexedDB fica na pasta do app.

const BANCO = 'eng-campo';
/**
 * As lojas: `estado` (pareamento, dados), `fila` (inspeções por uuid), `fotos` (data: por id local),
 * `mudancas` (o que o RT criou ou mudou no celular, por uuid; 1.1) e `arquivos` (os arquivos dos
 * equipamentos baixados do ERP, `rev-<revisão>`, e os anexados no celular, `anexo-<uuid>`; 1.1).
 */
export type Loja = 'estado' | 'fila' | 'fotos' | 'mudancas' | 'arquivos';
const LOJAS: Loja[] = ['estado', 'fila', 'fotos', 'mudancas', 'arquivos'];

let aberto: Promise<IDBDatabase> | null = null;

/** Abre o banco (cria as lojas que faltam: a versão 2, do Eng Campo 1.1, trouxe `mudancas` e `arquivos`). */
function abrir(): Promise<IDBDatabase> {
  aberto ??= new Promise((ok, falha) => {
    const p = indexedDB.open(BANCO, 2);
    p.onupgradeneeded = () => {
      for (const l of LOJAS) if (!p.result.objectStoreNames.contains(l)) p.result.createObjectStore(l);
    };
    p.onsuccess = () => ok(p.result);
    p.onerror = () => falha(p.error);
  });
  return aberto;
}

/** Faz uma operação numa loja e espera terminar. */
async function operar<T>(loja: Loja, modo: IDBTransactionMode, f: (s: IDBObjectStore) => IDBRequest<T>): Promise<T> {
  const db = await abrir();
  return new Promise((ok, falha) => {
    const t = db.transaction(loja, modo);
    const r = f(t.objectStore(loja));
    t.oncomplete = () => ok(r.result);
    t.onerror = () => falha(t.error);
  });
}

/** O valor guardado (ou `undefined`). */
export const ler = <T>(loja: Loja, chave: string) => operar<T | undefined>(loja, 'readonly', (s) => s.get(chave));
/** Guarda o valor. */
export const gravar = (loja: Loja, chave: string, valor: unknown) => operar(loja, 'readwrite', (s) => s.put(valor, chave)).then(() => {});
/** Apaga o valor. */
export const apagar = (loja: Loja, chave: string) => operar(loja, 'readwrite', (s) => s.delete(chave)).then(() => {});
/** Todos os valores da loja. */
export const todos = <T>(loja: Loja) => operar<T[]>(loja, 'readonly', (s) => s.getAll());
/** [F32-R02] Os pares chave → valor da loja (a cópia de segurança; as duas listas vêm na mesma ordem das chaves). */
export async function entradas(loja: Loja): Promise<[string, unknown][]> {
  const ks = await operar<IDBValidKey[]>(loja, 'readonly', (s) => s.getAllKeys());
  const vs = await operar<unknown[]>(loja, 'readonly', (s) => s.getAll());
  return ks.map((k, i) => [String(k), vs[i]]);
}
/** As chaves da loja. */
export const chaves = (loja: Loja) => operar<IDBValidKey[]>(loja, 'readonly', (s) => s.getAllKeys()).then((l) => l.map(String));
