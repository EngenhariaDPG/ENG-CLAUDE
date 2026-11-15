// Atalho "N" (novo registro no contexto): cada tela registra o que fazer.
// Uso dentro de um componente: $effect(() => aoNovo(() => (modal = true)));
export function aoNovo(fn: () => void): () => void {
  const h = () => fn();
  window.addEventListener('eng:novo', h);
  return () => window.removeEventListener('eng:novo', h);
}
