import '@fontsource/ibm-plex-sans/latin-400.css';
import '@fontsource/ibm-plex-sans/latin-500.css';
import '@fontsource/ibm-plex-sans/latin-600.css';
import '@fontsource/ibm-plex-mono/latin-400.css';
import '@fontsource/ibm-plex-mono/latin-500.css';
import './app.css';
import { mount } from 'svelte';
import App from './App.svelte';

// Tema: o salvo; sem preferência, o grafite (2.5: o escuro é o padrão, como nos programas de CAD)
function aplicarTema() {
  let salvo: string | null = null;
  try {
    salvo = localStorage.getItem('eng-tema');
  } catch {
    /* sem storage */
  }
  const escuro = salvo !== 'claro';
  document.documentElement.classList.toggle('dark', escuro);
}
aplicarTema();

const app = mount(App, { target: document.getElementById('app')! });
// a tela estática do index.html (enquanto o JavaScript carrega) sai quando o Eng monta
document.getElementById('abertura')?.remove();
export default app;
