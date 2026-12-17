// Entrada das telas do Eng Obras (`obras.html`, construído em `dist-obras` com `pnpm build:obras`): o programa
// avulso das obras do CNO. Usa o mesmo visual e os mesmos componentes do Eng ($lib/ui).
import '@fontsource/ibm-plex-sans/latin-400.css';
import '@fontsource/ibm-plex-sans/latin-500.css';
import '@fontsource/ibm-plex-sans/latin-600.css';
import '@fontsource/ibm-plex-mono/latin-400.css';
import '@fontsource/ibm-plex-mono/latin-500.css';
import '../app.css';
import { mount } from 'svelte';
import App from './App.svelte';

// Tema: o salvo; sem preferência, o grafite (como o Eng)
let salvo: string | null = null;
try {
  salvo = localStorage.getItem('eng-obras-tema');
} catch {
  /* sem storage */
}
document.documentElement.classList.toggle('dark', salvo !== 'claro');

const app = mount(App, { target: document.getElementById('app')! });
export default app;
