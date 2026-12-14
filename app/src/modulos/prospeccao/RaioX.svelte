<script lang="ts">
  import { abrirLink, copiar } from '$lib/api';
  import type { RaioXGravado } from '$lib/tipos';
  import { cnpj, dataHora, moeda, SITUACAO_VALIDACAO, telefone, TOM_VALIDACAO } from '$lib/formato';
  import Badge from '$lib/ui/Badge.svelte';
  import Icone from '$lib/ui/Icone.svelte';

  let {
    raio,
    gerando = false,
    etapa = '',
    iaDisponivel = true,
    ongerar,
  }: {
    raio: RaioXGravado | null;
    gerando?: boolean;
    etapa?: string;
    iaDisponivel?: boolean;
    ongerar?: (ia: boolean) => void;
  } = $props();

  const r = $derived(raio?.dados);
  const rotuloTema = (c: string) => r?.temas.find((t) => t[0] === c)?.[1] ?? c;
  const NOME_FONTE: Record<string, string> = {
    receita: 'Receita', site: 'site', busca: 'busca', maps: 'Google Maps', cnes: 'CNES', autocompletar: 'pesquisas no Google',
    licitacoes: 'licitações (PNCP)', bndes: 'BNDES', djen: 'Diário de Justiça', pgfn: 'dívida ativa (PGFN)', sif: 'inspeção federal (SIF)',
    semad: 'licença ambiental (Semad)', instagram: 'Instagram', facebook: 'Facebook', redes: 'redes sociais',
    nr4: 'NR-4', obrigacoes: 'tabela de obrigações',
    // fase 10 (F10-R01 a F10-R04, F10-R08)
    sancoes: 'empresas punidas (CEIS e CNEP)', rntrc: 'transportadoras (RNTRC)', cadastur: 'hotéis (Cadastur)',
    cnes_equip: 'equipamentos de saúde (CNES)', cno: 'obras (CNO)',
    // fase 23 (F23-R01, F23-R02, F23-R08)
    obrasgov: 'obras federais (Obrasgov.br)', diarios: 'diários oficiais (Querido Diário)', osm: 'planta do prédio (OpenStreetMap)',
    // fase 24
    diario_jf: 'diário oficial de Juiz de Fora', transparencia: 'contratos federais (Portal da Transparência)', vagas: 'vagas de emprego',
    ibama_ctf: 'atividades poluidoras (CTF do IBAMA)', inep_escolas: 'escolas (Censo Escolar)',
  };
  const TOM_SITUACAO: Record<string, 'verde' | 'cinza' | 'vermelho' | 'amarelo'> = { ok: 'verde', nada: 'cinza', pulado: 'cinza', falhou: 'vermelho', bloqueado: 'amarelo' };
  let evidenciaAberta = $state<number | null>(null);
  const fonteCurta = (f: string | null) => (!f ? '' : f === 'Receita' || f === 'IA' ? f : f.replace(/^https?:\/\/(www\.)?/, '').split('/')[0]);

  function texto(): string {
    if (!r) return '';
    const l = [`RAIO-X DO CLIENTE — ${r.perfil.nome}`, '', r.resumo];
    if (r.aderencia !== null) l.push(`Aderência: ${r.aderencia}/100${r.justificativa ? ' — ' + r.justificativa : ''}`);
    if (r.servicos.length) l.push('', 'SERVIÇOS INDICADOS', ...r.servicos.map((s) => `• ${s.nome} (${s.motivos.join('; ')})`));
    if (r.necessidades.length) l.push('', 'NECESSIDADES', ...r.necessidades.map((n) => `• ${n.rotulo}${n.norma ? ` (${n.norma})` : ''}: ${n.evidencias.map((e) => 'E' + e).join(', ')}${n.motivo ? ' — ' + n.motivo : ''}`));
    if (r.evidencias.length) l.push('', 'EVIDÊNCIAS', ...r.evidencias.map((e) => `E${e.numero} [${NOME_FONTE[e.fonte] ?? e.fonte}] ${e.fato}${e.url ? ` (${e.url})` : ''}`));
    else if (r.sinais.length) l.push('', 'SINAIS', ...r.sinais.map((s) => `• [${rotuloTema(s.tema)}] ${s.texto}${s.fonte ? ` (${fonteCurta(s.fonte)})` : ''}`));
    if (r.atencao.length) l.push('', 'ATENÇÃO', ...r.atencao.map((s) => `• ${s}`));
    if (r.perguntas.length) l.push('', 'PERGUNTAS PARA A CONVERSA', ...r.perguntas.map((s, i) => `${i + 1}. ${s}`));
    l.push('', `COMO ABORDAR: ${r.abordagem}`);
    return l.join('\n');
  }
</script>

<section class="card">
  <div class="card-titulo flex flex-wrap items-center gap-2">
    <Icone nome="raiox" tamanho={15} /> Raio-X do cliente
    {#if raio}
      <Badge texto={raio.origem === 'ia' ? 'com IA' : 'dados e regras'} tom={raio.origem === 'ia' ? 'azul' : 'cinza'} />
      <span class="font-normal text-texto-3">{dataHora(raio.gerado_em)}</span>
    {/if}
    <span class="ml-auto flex gap-1.5">
      {#if raio}<button class="btn btn-sm btn-fantasma" onclick={() => copiar(texto())} title="Copiar o Raio-X em texto"><Icone nome="copiar" tamanho={12} />Copiar</button>{/if}
      {#if ongerar}
        <button class="btn btn-sm" disabled={gerando} onclick={() => ongerar?.(iaDisponivel)} title={iaDisponivel ? 'Dados, regras e análise da IA' : 'IA não instalada: só dados e regras'}>
          {gerando ? 'Gerando…' : raio ? 'Gerar de novo' : 'Gerar Raio-X'}
        </button>
      {/if}
    </span>
  </div>

  {#if gerando}
    <div class="flex items-center gap-2 px-4 py-3 t-texto text-texto-2"><span class="inline-block h-3 w-3 animate-spin rounded-full border-2 border-borda-forte border-t-acento"></span>{etapa || 'Montando o Raio-X…'}</div>
  {/if}

  {#if !r}
    {#if !gerando}<p class="px-4 py-3 t-texto text-texto-3">Ainda sem Raio-X. Ele junta a Receita, o site, a busca, o Google Maps, o CNES (saúde) e o que se pesquisa sobre a empresa em evidências numeradas, e mostra do que ela precisa e quais serviços seus atendem.</p>{/if}
  {:else}
    <div class="space-y-4 p-4 t-texto">
      <div>
        <p class="leading-relaxed">{r.resumo}</p>
        {#if r.aderencia !== null}
          <p class="mt-1.5 t-legenda text-texto-2"><b class="text-texto">Aderência {r.aderencia}/100</b>{r.justificativa ? ` — ${r.justificativa}` : ''}</p>
        {/if}
      </div>

      {#if r.necessidades.length}
        <div>
          <div class="rotulo">Do que a empresa precisa <span class="font-normal text-texto-3">(cada necessidade com as evidências)</span></div>
          <ul class="space-y-1">
            {#each r.necessidades as n (n.tema)}
              <li class="t-legenda">
                <b>{n.rotulo}</b>{#if n.norma}<span class="text-texto-3"> · {n.norma}</span>{/if}
                {#each n.evidencias as e (e)}<button class="ml-1 rounded-[2px] bg-superficie-2 px-1 font-mono t-legenda hover:bg-acento-suave" onclick={() => (evidenciaAberta = e)} title="Ver a evidência">E{e}</button>{/each}
                {#if n.motivo}<span class="text-texto-2"> — {n.motivo}</span>{/if}
              </li>
            {/each}
          </ul>
        </div>
      {/if}

      {#if r.servicos.length}
        <div>
          <div class="rotulo">Serviços indicados</div>
          <div class="grid gap-2 sm:grid-cols-2">
            {#each r.servicos as s (s.servico_id)}
              <div class="rounded-[2px] border border-acento/25 bg-acento-suave px-3 py-2">
                <div class="font-medium text-acento">{s.nome}</div>
                <ul class="mt-0.5 t-legenda text-texto-2">{#each s.motivos as m, i (i)}<li>• {m}</li>{/each}</ul>
              </div>
            {/each}
          </div>
        </div>
      {/if}

      {#if r.evidencias.length}
        <div>
          <div class="rotulo">Evidências <span class="font-normal text-texto-3">({r.evidencias.length})</span></div>
          <ul class="space-y-1">
            {#each r.evidencias as e (e.numero)}
              <li class="t-legenda {evidenciaAberta === e.numero ? 'rounded-[2px] bg-acento-suave px-1' : ''} {e.risco ? 'text-perigo' : ''}">
                <span class="font-mono t-legenda text-texto-3">E{e.numero}</span>
                <span class="text-texto-3">{NOME_FONTE[e.fonte] ?? e.fonte}{e.risco ? ' · risco' : e.tema ? ' · ' + rotuloTema(e.tema) : ''}:</span> {e.fato}
                {#if e.data}<span class="text-texto-3"> ({e.data.split('-').reverse().join('/')})</span>{/if}
                {#if e.url}<button class="link ml-1 t-legenda" onclick={() => e.url && abrirLink(e.url)}>abrir</button>{/if}
              </li>
            {/each}
          </ul>
        </div>
      {:else if r.temas.length || r.sinais.length}
        <div>
          <div class="rotulo">Sinais encontrados</div>
          <div class="mb-1.5 flex flex-wrap gap-1">{#each r.temas as [c, rot] (c)}<Badge texto={rot} tom="azul" />{/each}</div>
          <ul class="space-y-1">
            {#each r.sinais as s, i (i)}
              <li class="t-legenda">
                <span class="text-texto-3">{rotuloTema(s.tema)}:</span> {s.texto}
                {#if s.fonte && s.fonte.startsWith('http')}<button class="link ml-1 t-legenda" onclick={() => s.fonte && abrirLink(s.fonte)}>{fonteCurta(s.fonte)}</button>{:else if s.fonte}<span class="ml-1 t-legenda text-texto-3">({s.fonte})</span>{/if}
              </li>
            {/each}
          </ul>
        </div>
      {/if}

      {#if r.observacoes.length}
        <div>
          <div class="rotulo">O que chama atenção</div>
          <ul class="list-disc space-y-0.5 pl-5">{#each r.observacoes as o, i (i)}<li>{o}</li>{/each}</ul>
        </div>
      {/if}

      {#if r.atencao.length}
        <div class="rounded-[2px] border border-alerta/30 bg-alerta-suave px-3 py-2 text-alerta">
          <div class="mb-0.5 t-legenda font-semibold tracking-wide uppercase">Atenção</div>
          <ul class="space-y-0.5">{#each r.atencao as a, i (i)}<li>• {a}</li>{/each}</ul>
        </div>
      {/if}

      <div class="grid gap-4 md:grid-cols-2">
        <div>
          <div class="rotulo">Quem é</div>
          <dl class="grid grid-cols-[110px_1fr] gap-x-2 gap-y-1 t-legenda">
            <dt class="text-texto-2">Razão social</dt><dd>{r.perfil.razao_social}</dd>
            {#if r.perfil.cnpj}<dt class="text-texto-2">CNPJ</dt><dd>{cnpj(r.perfil.cnpj)}</dd>{/if}
            {#if r.perfil.porte}<dt class="text-texto-2">Porte</dt><dd>{r.perfil.porte}</dd>{/if}
            {#if r.perfil.capital_social}<dt class="text-texto-2">Capital social</dt><dd>{moeda(r.perfil.capital_social)}</dd>{/if}
            {#if r.perfil.idade_anos !== null}<dt class="text-texto-2">Idade</dt><dd>{r.perfil.idade_anos} anos</dd>{/if}
            {#if r.perfil.cidade}<dt class="text-texto-2">Local</dt><dd>{r.perfil.cidade}{r.perfil.uf ? '/' + r.perfil.uf : ''}</dd>{/if}
            {#if r.perfil.estabelecimentos}<dt class="text-texto-2">Estabelecimentos</dt><dd>{r.perfil.estabelecimentos} (matriz e filiais)</dd>{/if}
            {#if r.perfil.atividade}<dt class="text-texto-2">Atividade</dt><dd>{r.perfil.atividade}</dd>{/if}
            {#if r.perfil.atividades_secundarias.length}<dt class="text-texto-2">Também faz</dt><dd>{r.perfil.atividades_secundarias.join('; ')}</dd>{/if}
            {#if r.perfil.socios.length}<dt class="text-texto-2">Sócios</dt><dd>{r.perfil.socios.join('; ')}</dd>{/if}
            {#if r.perfil.decisor}<dt class="text-texto-2">Quem decide</dt><dd class="font-medium">{r.perfil.decisor}</dd>{/if}
          </dl>
        </div>
        <div>
          <div class="rotulo">Presença e contatos</div>
          <dl class="grid grid-cols-[110px_1fr] gap-x-2 gap-y-1 t-legenda">
            <dt class="text-texto-2">Site</dt><dd>{#if r.presenca.site}<button class="link" onclick={() => r?.presenca.site && abrirLink(r.presenca.site)}>{r.presenca.site.replace(/^https?:\/\/(www\.)?/, '').replace(/\/$/, '')}</button> <span class="text-texto-3">({r.presenca.paginas_lidas} pág.)</span>{:else}<span class="text-texto-3">não encontrado</span>{/if}</dd>
            {#if r.presenca.redes.length}<dt class="text-texto-2">Redes</dt><dd>{#each r.presenca.redes as rd (rd)}<button class="link mr-2" onclick={() => abrirLink(rd)}>{rd.replace(/^https?:\/\/(www\.)?/, '').split('/')[0]}</button>{/each}</dd>{/if}
            {#if r.presenca.maps}<dt class="text-texto-2">Google Maps</dt><dd>{#if r.presenca.maps.startsWith('http')}<button class="link" onclick={() => r?.presenca.maps && abrirLink(r.presenca.maps)}>abrir no Maps</button>{:else}{r.presenca.maps}{/if}</dd>{/if}
            {#if r.presenca.contatos}<dt class="text-texto-2">Contatos</dt><dd><Badge texto={SITUACAO_VALIDACAO[r.presenca.contatos] ?? r.presenca.contatos} tom={TOM_VALIDACAO[r.presenca.contatos] ?? 'cinza'} /></dd>{/if}
            {#if r.presenca.telefone}<dt class="text-texto-2">Telefone</dt><dd>{telefone(r.presenca.telefone)}</dd>{/if}
            {#if r.presenca.whatsapp}<dt class="text-texto-2">WhatsApp</dt><dd>{telefone(r.presenca.whatsapp)}</dd>{/if}
            {#if r.presenca.email}<dt class="text-texto-2">E-mail</dt><dd>{r.presenca.email}</dd>{/if}
          </dl>
        </div>
      </div>

      {#if r.links.length}
        <div>
          <div class="rotulo">Consultas para você abrir <span class="font-normal text-texto-3">(pedem captcha ou login)</span></div>
          <ul class="space-y-1">
            {#each r.links as k (k.url)}
              <li class="t-legenda"><button class="link" onclick={() => abrirLink(k.url)}>{k.rotulo}</button> <span class="text-texto-3">— {k.motivo}</span></li>
            {/each}
          </ul>
          {#if r.perfil.cnpj}<button class="btn btn-sm btn-fantasma mt-1" onclick={() => r?.perfil.cnpj && copiar(r.perfil.cnpj)}><Icone nome="copiar" tamanho={12} />Copiar o CNPJ</button>{/if}
        </div>
      {/if}

      {#if r.consultas.length}
        <div class="flex flex-wrap gap-1.5 t-legenda">
          {#each r.consultas as c, i (i)}
            <span title={c.detalhe}><Badge texto={`${NOME_FONTE[c.fonte] ?? c.fonte}: ${c.situacao}`} tom={TOM_SITUACAO[c.situacao] ?? 'cinza'} /></span>
          {/each}
        </div>
      {/if}

      {#if r.perguntas.length}
        <div>
          <div class="rotulo">Perguntas para a conversa</div>
          <ol class="list-decimal space-y-0.5 pl-5">{#each r.perguntas as p, i (i)}<li>{p}</li>{/each}</ol>
        </div>
      {/if}
      <div class="rounded-[2px] bg-superficie-2 px-3 py-2"><span class="font-medium">Como abordar:</span> {r.abordagem}</div>
    </div>
  {/if}
</section>
