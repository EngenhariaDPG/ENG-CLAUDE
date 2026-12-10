// A navegação do Eng Campo (fase 15, F15-R01): uma pilha de telas, a partir da tela inicial de ícones.
//
// Cada tela nova entra no histórico do navegador (`history.pushState`). Assim o botão voltar do Android (que volta o
// histórico do WebView) e o "‹" do alto voltam uma tela; na tela inicial, o voltar do Android fecha o app. O estado
// do histórico guarda o tamanho da pilha: o `popstate` corta a pilha até ele (vale também para voltar várias de uma vez).

/** As telas do Eng Campo e o que cada uma precisa. */
export type Tela =
  | { nome: 'inicio' }
  | { nome: 'parear' }
  | { nome: 'ajustes' }
  | { nome: 'fila' }
  | { nome: 'equipamentos' }
  | { nome: 'equipamento'; id: number }
  | { nome: 'novo-equipamento' }
  | { nome: 'inspecionar'; id: number }
  | { nome: 'clientes' }
  | { nome: 'cliente'; id: number }
  | { nome: 'cliente-form'; id: number | null }
  | { nome: 'obras' }
  | { nome: 'obra'; id: number }
  | { nome: 'obra-form'; id: number | null }
  | { nome: 'inspecoes' }
  | { nome: 'inspecao'; uuid: string }
  | { nome: 'corrigir-inspecao'; uuid: string }
  // fase 16 (F16-R02)
  | { nome: 'laudo'; uuid: string }
  // fase 16 (F16-R03): o modelo de checklist (id nulo = novo; `pronto` = a chave do modelo pronto de onde copia)
  | { nome: 'modelos' }
  | { nome: 'modelo'; id: number | null; pronto?: string | null };

/** O título de cada tela no alto (a inicial mostra o nome do app). */
export const TITULO: Record<Tela['nome'], string> = {
  inicio: 'Eng Campo',
  parear: 'Parear',
  ajustes: 'Ajustes',
  fila: 'Para enviar',
  equipamentos: 'Equipamentos',
  equipamento: 'Equipamento',
  'novo-equipamento': 'Equipamento novo',
  inspecionar: 'Inspeção',
  clientes: 'Clientes',
  cliente: 'Cliente',
  'cliente-form': 'Cliente',
  obras: 'Obras',
  obra: 'Obra',
  'obra-form': 'Obra',
  inspecoes: 'Inspeções',
  inspecao: 'Inspeção',
  'corrigir-inspecao': 'Correção da inspeção',
  laudo: 'Laudo técnico',
  modelos: 'Modelos de checklist',
  modelo: 'Modelo de checklist',
};

/** A pilha de telas (a primeira é sempre a inicial). */
export const nav = $state<{ pilha: Tela[] }>({ pilha: [{ nome: 'inicio' }] });

/** A tela de cima da pilha. */
export const atual = (): Tela => nav.pilha[nav.pilha.length - 1];

/** Abre a tela `t` por cima da atual. */
export function ir(t: Tela): void {
  nav.pilha = [...nav.pilha, t];
  history.pushState({ n: nav.pilha.length }, '');
  window.scrollTo?.(0, 0);
}

/** Troca a tela atual por `t` (o voltar não passa pela trocada: o formulário salvo vira a ficha). */
export function trocar(t: Tela): void {
  nav.pilha = [...nav.pilha.slice(0, -1), t];
  window.scrollTo?.(0, 0);
}

/** Volta uma tela (o mesmo que o voltar do Android). */
export function voltar(): void {
  if (nav.pilha.length > 1) history.back();
}

/** Quem espera o próximo `popstate` (a volta à tela inicial termina quando o navegador volta o histórico). */
let aoVoltar: (() => void)[] = [];

/** Volta à tela inicial, de uma vez; termina quando o histórico voltou (aí pode abrir outra tela). */
export function inicio(): Promise<void> {
  if (nav.pilha.length <= 1) return Promise.resolve();
  return new Promise((pronto) => {
    aoVoltar.push(pronto);
    history.go(-(nav.pilha.length - 1));
  });
}

/** Liga a pilha ao histórico do navegador (uma vez, na abertura do app). */
export function ligarHistorico(): void {
  history.replaceState({ n: 1 }, '');
  window.addEventListener('popstate', (e) => {
    const n = Math.max(1, Number((e.state as { n?: number } | null)?.n ?? 1));
    nav.pilha = nav.pilha.slice(0, n);
    window.scrollTo?.(0, 0);
    const esperando = aoVoltar;
    aoVoltar = [];
    for (const f of esperando) f();
  });
}
