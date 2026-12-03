<script lang="ts">
  // A biblioteca de imagens do relatório (fase 11, F11-R04): o logo, o selo do CREA, o carimbo. Só PNG e JPEG (o
  // PDF não abre outro formato). A imagem arquivada sai da lista dos blocos, mas o modelo que já usa continua com ela.
  import { executar } from '../../../api';
  import type { ImagemRelatorio } from '../../../gerado/api';
  import { toast } from '$lib/toast.svelte';
  import { IMAGEM_MAXIMA, lerComoEndereco } from './comum';

  let { imagens = $bindable(), onmudou }: { imagens: ImagemRelatorio[]; onmudou?: () => void } = $props();

  async function guardar(arquivos: FileList | null) {
    for (const arq of Array.from(arquivos ?? [])) {
      if (arq.size > IMAGEM_MAXIMA) {
        toast.erro(`${arq.name}: a imagem passa de 5 MB`);
        continue;
      }
      const i = await executar('equipamento_imagem_guardar', { nome: arq.name, conteudo: await lerComoEndereco(arq) }, 'Imagem na biblioteca');
      if (i) imagens = [...imagens, i];
    }
    onmudou?.();
  }
  async function arquivar(i: ImagemRelatorio) {
    if (await executar('equipamento_imagem_arquivar', { id: i.id, arquivar: true }, 'Imagem arquivada')) {
      imagens = imagens.filter((x) => x.id !== i.id);
      onmudou?.();
    }
  }
</script>

<div class="space-y-2" data-biblioteca>
  <div class="flex flex-wrap gap-3">
    {#each imagens as i (i.id)}
      <div class="w-36 space-y-1 rounded-[2px] border border-borda p-2" data-imagem={i.id}>
        {#if i.endereco}<img class="h-16 w-full object-contain" src={i.endereco} alt={i.nome} />{:else}<div class="h-16 t-legenda text-texto-3">Arquivo sumiu</div>{/if}
        <p class="truncate t-legenda" title={i.nome}>{i.nome}</p>
        <button class="btn btn-fantasma w-full t-legenda text-perigo" onclick={() => arquivar(i)}>Arquivar</button>
      </div>
    {/each}
    {#if !imagens.length}<p class="t-legenda text-texto-3">Nenhuma imagem ainda. Ponha o logo, o selo do CREA ou o carimbo.</p>{/if}
  </div>
  <label class="btn cursor-pointer">Pôr imagens (PNG ou JPEG)<input class="hidden" type="file" accept="image/png,image/jpeg" multiple onchange={(e) => guardar(e.currentTarget.files)} data-por-imagem /></label>
</div>
