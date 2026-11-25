// Entrada do Eng Campo (fase 8, etapa E3): o aplicativo do celular Android do RT (`campo.html`,
// construído em `dist-campo` com `pnpm build:campo`; o Tauri do `campo/` embute no APK).
import '@fontsource/ibm-plex-sans/latin-400.css';
import '@fontsource/ibm-plex-sans/latin-500.css';
import '@fontsource/ibm-plex-sans/latin-600.css';
import '../app.css';
import '../erp/tema.css';
import { mount } from 'svelte';
import App from './App.svelte';

const app = mount(App, { target: document.getElementById('app')! });
export default app;
