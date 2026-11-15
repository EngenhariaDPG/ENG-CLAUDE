// Entrada das telas do Eng ERP (`erp.html`, construído em `dist-erp` com `pnpm build:erp`).
import '@fontsource/ibm-plex-sans/latin-400.css';
import '@fontsource/ibm-plex-sans/latin-500.css';
import '@fontsource/ibm-plex-sans/latin-600.css';
import '@fontsource/ibm-plex-mono/latin-400.css';
import '@fontsource/ibm-plex-mono/latin-500.css';
import '../app.css';
import './tema.css';
import { mount } from 'svelte';
import App from './App.svelte';

// Tema: o salvo; sem preferência, o grafite (o mesmo padrão do Comercial, com a chave do ERP)
let salvo: string | null = null;
try {
  salvo = localStorage.getItem('eng-erp-tema');
} catch {
  /* sem storage */
}
document.documentElement.classList.toggle('dark', salvo !== 'claro');

const app = mount(App, { target: document.getElementById('app')! });
document.getElementById('abertura')?.remove();
export default app;
