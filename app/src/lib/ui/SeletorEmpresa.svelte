<script lang="ts">
  import { chamar } from '../api';
  import type { EmpresaLista } from '../tipos';
  import { cnpj, nomeEmpresa } from '../formato';

  let {
    empresaId = $bindable<number | null>(null),
    nome = '',
    erro = false,
    disabled = false,
    papel = '',
  }: { empresaId?: number | null; nome?: string; erro?: boolean; disabled?: boolean; papel?: '' | 'cliente' | 'fornecedor' } = $props();

  let texto = $state(nome);
  let opcoes = $state<EmpresaLista[]>([]);
  let aberto = $state(false);
  let ativo = $state(0);
  let timer: ReturnType<typeof setTimeout> | undefined;

  function buscar() {
    clearTimeout(timer);
    timer = setTimeout(async () => {
      try {
        opcoes = await chamar('empresa_listar', { filtro: { texto, limite: 8, papel: papel || null } });
        ativo = 0;
        aberto = true;
      } catch {
        opcoes = [];
      }
    }, 150);
  }

  function escolher(e: EmpresaLista) {
    empresaId = e.id;
    texto = nomeEmpresa(e);
    aberto = false;
  }

  function tecla(ev: KeyboardEvent) {
    if (!aberto || !opcoes.length) return;
    if (ev.key === 'ArrowDown') { ev.preventDefault(); ativo = Math.min(ativo + 1, opcoes.length - 1); }
    else if (ev.key === 'ArrowUp') { ev.preventDefault(); ativo = Math.max(ativo - 1, 0); }
    else if (ev.key === 'Enter' && !ev.ctrlKey) { ev.preventDefault(); escolher(opcoes[ativo]); }
    else if (ev.key === 'Escape') { ev.stopPropagation(); aberto = false; }
  }
</script>

<div class="relative">
  <input class="input {erro ? 'input-erro' : ''}" placeholder="Buscar empresa por nome, CNPJ ou cidade…" {disabled}
    value={texto}
    oninput={(e) => { texto = (e.target as HTMLInputElement).value; empresaId = null; buscar(); }}
    onfocus={() => { if (!empresaId) buscar(); }}
    onblur={() => setTimeout(() => (aberto = false), 150)}
    onkeydown={tecla} />
  {#if aberto && opcoes.length}
    <ul class="card absolute z-50 mt-1 max-h-64 w-full overflow-y-auto py-1">
      {#each opcoes as o, i (o.id)}
        <li>
          <button type="button" class="flex w-full flex-col px-3 py-1.5 text-left {i === ativo ? 'bg-acento-suave' : 'hover:bg-superficie-2'}"
            onmousedown={(e) => { e.preventDefault(); escolher(o); }}>
            <span class="text-[13px] font-medium">{nomeEmpresa(o)}</span>
            <span class="text-[11px] text-texto-3">{[o.codigo, o.cidade, o.cnpj ? cnpj(o.cnpj) : null].filter(Boolean).join(' · ')}</span>
          </button>
        </li>
      {/each}
    </ul>
  {/if}
</div>
