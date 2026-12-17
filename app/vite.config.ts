import { defineConfig } from 'vite';
import { svelte } from '@sveltejs/vite-plugin-svelte';
import tailwindcss from '@tailwindcss/vite';
import { fileURLToPath } from 'node:url';

// Em desenvolvimento, /api vai para o servidor local `eng serve` (porta 8787).
// `--mode erp` constrói as telas do Eng ERP (`erp.html`) em `dist-erp` (ADR 0040); o resto é igual.
// `--mode financeiro` constrói as telas do complemento Financeiro (ADR 0041).
// `--mode campo` constrói o Eng Campo (`campo.html`, fase 8) em `dist-campo`.
// `--mode obras` constrói o Eng Obras (`obras.html`, o programa avulso das obras do CNO) em `dist-obras`.
export default defineConfig(({ mode }) => ({
  plugins: [svelte(), tailwindcss()],
  // `$lib/...` = o que é comum a todos os módulos (api, ui, formato, tipos, kit de formulários)
  resolve: { alias: { $lib: fileURLToPath(new URL('./src/lib', import.meta.url)) } },
  clearScreen: false,
  server: {
    port: 5173,
    strictPort: true,
    proxy: { '/api': 'http://127.0.0.1:8787' },
  },
  // `--mode financeiro`: as telas do complemento Financeiro (ADR 0041) como um módulo só, que o ERP
  // carrega do pacote assinado (`montar(elemento, contexto)`), em `erp/complementos/financeiro/telas`.
  define: mode === 'financeiro' ? { 'process.env.NODE_ENV': '"production"' } : {},
  publicDir: mode === 'financeiro' ? false : 'public',
  build:
    mode === 'erp'
      ? { target: 'es2021', outDir: 'dist-erp', emptyOutDir: true, rollupOptions: { input: 'erp.html' } }
      : mode === 'obras'
        ? { target: 'es2021', outDir: 'dist-obras', emptyOutDir: true, rollupOptions: { input: 'obras.html' } }
      : mode === 'campo'
        // fase 8: o Eng Campo (celular Android), embutido no APK pelo Tauri do `campo/`
        ? { target: 'es2021', outDir: 'dist-campo', emptyOutDir: true, rollupOptions: { input: 'campo.html' } }
      : mode === 'financeiro'
        ? {
            target: 'es2021',
            outDir: '../erp/complementos/financeiro/telas',
            emptyOutDir: true,
            cssCodeSplit: false,
            lib: { entry: 'src/complementos/financeiro/main.ts', formats: ['es'], fileName: () => 'financeiro.js' },
            rollupOptions: { output: { assetFileNames: 'financeiro[extname]' } },
          }
        : { target: 'es2021', outDir: 'dist', emptyOutDir: true },
  test: { environment: 'node' },
}));
