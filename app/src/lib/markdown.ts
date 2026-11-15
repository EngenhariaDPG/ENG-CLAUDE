// Markdown mínimo para os manuais (ERP 0.9): títulos (#, ##, ###), parágrafos, listas com "- " ou
// "1.", **negrito**, `código` e citações ">" viram HTML. O texto é escapado antes: nada do arquivo
// vira tag por acidente. Não é um Markdown completo — só o que os manuais usam.

/** Uma seção do manual: o título (##) e o HTML dela. */
export interface Secao {
  /** Âncora (o título sem acento, com hífens). */
  id: string;
  /** O título como está no manual. */
  titulo: string;
  /** O HTML do corpo. */
  html: string;
  /** O texto puro (para a busca). */
  texto: string;
}

const escapar = (t: string) => t.replace(/&/g, '&amp;').replace(/</g, '&lt;').replace(/>/g, '&gt;').replace(/"/g, '&quot;');

/** **negrito** e `código` (depois de escapar). */
function emLinha(t: string): string {
  return escapar(t)
    .replace(/\*\*(.+?)\*\*/g, '<b>$1</b>')
    .replace(/`([^`]+)`/g, '<code>$1</code>');
}

/** "Ordens de serviço" → "ordens-de-servico". */
export function ancora(t: string): string {
  return t
    .normalize('NFD')
    .replace(/[̀-ͯ]/g, '')
    .toLowerCase()
    .replace(/[^a-z0-9]+/g, '-')
    .replace(/^-|-$/g, '');
}

/** O Markdown em HTML. */
export function paraHtml(md: string): string {
  const out: string[] = [];
  let par: string[] = [];
  let lista: { tipo: 'ul' | 'ol'; itens: string[] } | null = null;
  const fecharPar = () => {
    if (par.length) out.push(`<p>${emLinha(par.join(' '))}</p>`);
    par = [];
  };
  const fecharLista = () => {
    if (lista) out.push(`<${lista.tipo}>${lista.itens.map((i) => `<li>${emLinha(i)}</li>`).join('')}</${lista.tipo}>`);
    lista = null;
  };
  for (const bruta of md.split(/\r?\n/)) {
    const l = bruta.trimEnd();
    const titulo = /^(#{1,3})\s+(.*)$/.exec(l);
    const item = /^\s*(?:-|\d+\.)\s+(.*)$/.exec(l);
    if (titulo) {
      fecharPar();
      fecharLista();
      const n = titulo[1].length + 1;
      out.push(`<h${n} id="${ancora(titulo[2])}">${emLinha(titulo[2])}</h${n}>`);
    } else if (item) {
      fecharPar();
      const tipo = /^\s*\d+\./.test(l) ? 'ol' : 'ul';
      if (lista && lista.tipo !== tipo) fecharLista();
      lista ??= { tipo, itens: [] };
      lista.itens.push(item[1]);
    } else if (!l.trim()) {
      fecharPar();
      fecharLista();
    } else if (lista && /^\s{2,}/.test(bruta)) {
      lista.itens[lista.itens.length - 1] += ' ' + l.trim();
    } else {
      fecharLista();
      par.push(l.replace(/^>\s?/, ''));
    }
  }
  fecharPar();
  fecharLista();
  return out.join('\n');
}

/** O manual em seções pelos títulos ## (o que vem antes do primeiro ## é a seção de abertura). */
export function secoes(md: string): Secao[] {
  const l: Secao[] = [];
  let titulo = '';
  let corpo: string[] = [];
  const fechar = () => {
    const texto = corpo.join('\n').trim();
    if (texto || titulo) l.push({ id: ancora(titulo || 'inicio'), titulo: titulo || 'Começo', html: paraHtml(texto), texto });
  };
  for (const linha of md.split(/\r?\n/)) {
    const h = /^##\s+(.*)$/.exec(linha);
    if (h) {
      fechar();
      titulo = h[1];
      corpo = [];
    } else if (!/^#\s/.test(linha)) {
      corpo.push(linha);
    }
  }
  fechar();
  return l;
}
