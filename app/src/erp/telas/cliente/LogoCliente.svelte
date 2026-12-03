<script lang="ts">
  // O logo do cliente (fase 11, F11-R04): o bloco de imagens dos relatórios de inspeção usa o logo do dono do
  // equipamento ("Logo do cliente do equipamento"). Só PNG ou JPEG. Tirar o logo deixa o cliente sem logo; a
  // auditoria guarda o de antes.
  import { onMount } from 'svelte';
  import { chamar, executar, tratarErro } from '../../api';
  import { toast } from '$lib/toast.svelte';
  import { IMAGEM_MAXIMA, lerComoEndereco } from '../equipamentos/modelos/comum';

  let { cliente }: { cliente: number } = $props();
  let logo = $state<string | null>(null);

  onMount(() => {
    chamar('equipamento_logo_cliente_ver', { parceiro_id: cliente }).then((l) => (logo = l), tratarErro);
  });
  async function trocar(arquivos: FileList | null) {
    const arq = arquivos?.[0];
    if (!arq) return;
    if (arq.size > IMAGEM_MAXIMA) return toast.erro('A imagem passa de 5 MB');
    const r = await executar('equipamento_logo_cliente_salvar', { parceiro_id: cliente, nome: arq.name, conteudo: await lerComoEndereco(arq) }, 'Logo do cliente gravado');
    if (r !== undefined && r !== null) logo = r;
  }
  async function tirarLogo() {
    await executar('equipamento_logo_cliente_salvar', { parceiro_id: cliente, conteudo: null }, 'Logo do cliente tirado');
    logo = await chamar('equipamento_logo_cliente_ver', { parceiro_id: cliente }).catch(() => null);
  }
</script>

<div class="flex flex-wrap items-center gap-3" data-logo-cliente>
  <span class="rotulo">Logo nos relatórios de inspeção</span>
  {#if logo}<img class="h-12 max-w-40 rounded-[2px] border border-borda object-contain" src={logo} alt="Logo do cliente" />{/if}
  <label class="btn btn-sm cursor-pointer">{logo ? 'Trocar o logo' : 'Pôr o logo'}<input class="hidden" type="file" accept="image/png,image/jpeg" onchange={(e) => trocar(e.currentTarget.files)} /></label>
  {#if logo}<button class="btn btn-sm btn-fantasma text-perigo" onclick={tirarLogo}>Tirar o logo</button>{/if}
</div>
