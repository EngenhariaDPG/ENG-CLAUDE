# ADR 0026 — Dossiê da empresa: evidências de fontes públicas, necessidades e a IA citando (2.23)

**Estado:** aceita (05/11/2026). Abre uma exceção à regra "até a 3.0 só correções" da ADR 0022, só para a pesquisa
de empresas.

**Contexto.** O Denys (05/11/2026): a pesquisa de empresas "está muito fraca"; ele a usa "pra entender o que a empresa
precisa", os serviços "têm que ser personalizados", tudo gratuito, com "scraping forte do Google Maps", licitações,
Justiça, redes sociais e as outras fontes livres levantadas no documento *Fontes de dados livres para a pesquisa de
empresas do Eng* (Claude Docs). Depois: "analise o código atual, defina as estratégias para adicionar essa pesquisa de
dados, e implemente isso; entenda como a IA deverá ler e lidar com esses dados também".

Como estava (2.22): o Raio-X lia a Receita, o site (até 6 páginas) e uma busca no DuckDuckGo; achava **sinais** por
palavras de um vocabulário fixo de temas; a IA recebia as páginas cruas cortadas e devolvia resumo, temas e serviços
(conferidos contra o vocabulário e o catálogo). Os temas apontavam para serviços **pelo nome** fixo no código.

**Decisão.**

1. **O Raio-X vira o dossiê da empresa, feito de evidências.** Uma evidência é um fato curto e verificável:
   `fonte` (receita, site, busca, maps, cnes, autocompletar…), `fato` (até ~200 caracteres), `url`, `data` quando a
   fonte tem, `tema` (opcional, do vocabulário) e `forca` (forte, média, fraca). Cada uma ganha um número (E1, E2…)
   que a tela e a IA usam. O Raio-X guarda também as **consultas feitas** (fonte, situação: ok, nada, falhou,
   bloqueado, pulado) e os **links para você abrir** (consultas com captcha ou login: Bombeiros, CNDT, CEAT do TRT,
   CEIS, DJEN, perfis em redes). Tudo continua no `crm.raio_x.dados` (JSONB); Raio-X antigo continua abrindo (os
   campos novos têm valor padrão e a tela mostra os `sinais` antigos quando não há evidências).
2. **Fonte = módulo com um contrato só:** recebe o alvo (nome, CNPJ, cidade, UF, CNAE, município IBGE) e devolve
   evidências + a situação da consulta. Nunca derruba o Raio-X: falha vira consulta "falhou" com o motivo. Fontes desta
   versão: Receita, site e busca (as de antes, agora como evidências), **Google Maps** (busca `tbm=map`, sem chave: nome,
   categorias, nota, avaliações, site, telefone, endereço, horário; lida pelo navegador embutido, porque o Google
   devolve "Sorry" 403 ao pedido HTTP direto do Eng — sem o navegador ligado, a consulta fica "bloqueado"), **CNES** (API aberta
   da Saúde; guardada por município em `crm.cnes_estabelecimento`, só para empresa de saúde) e **autocompletar do
   Google** (o que as pessoas pesquisam junto com o nome). Ritmo: uma consulta por fonte por empresa, intervalo entre
   acessos, pausa quando a fonte devolve bloqueio; o pedido parte de você (gerar o Raio-X), nunca em massa na fila.
3. **Temas ganham norma, e o catálogo diz quais temas cada serviço atende** (`crm.servico_catalogo.temas`, migração
   0014). É isso que personaliza: você marca no catálogo que "Inspeção NR-13" atende *vasos de pressão*, e toda
   evidência desse tema indica esse serviço. O nome fixo no código fica só como reserva para o serviço que ainda não tem temas marcados.
   Temas novos: saúde (gases medicinais, NR-32), inflamáveis (NR-20), eletricidade (NR-10) e incêndio (AVCB, SPDA).
4. **Necessidade = tema com evidência.** Sem IA, as regras transformam os temas das evidências em necessidades e as
   necessidades em serviços do catálogo. Com IA, ela **lê só a lista numerada de evidências** (no máximo 30, cada uma
   curta, as fortes primeiro) e um trecho curto do site, e devolve `necessidades` citando os números das evidências.
   A conferência descarta: tema fora do vocabulário, necessidade sem evidência válida, citação [E#] que não existe.
   **A IA não escolhe serviço**: os serviços saem das necessidades pelo catálogo (regra), então a IA não inventa
   serviço nem empresa. Resumo, observações, perguntas e abordagem continuam da IA, com as citações conferidas.
5. **Dado pessoal fica fora:** nada de processo de pessoa física, nome de reclamante ou dado de funcionário; só o que é
   da empresa e o nome/cargo de quem decide a compra (LGPD).

**Próximas fontes (mesmo contrato; feitas na 2.24, ver ADR 0027):** bases em lote cruzadas pelo CNPJ e importadas como a Receita
(TCE-MG licitantes, PNCP, ANP pontos de abastecimento, Semad licenças, BNDES, PGFN, SIF), Justiça do Trabalho pelo
DJEN (só de dentro do Brasil), redes sociais com a conta do escritório (uma empresa por vez), avaliações do Maps, e as
mesmas bases como filtro de público das campanhas.

**Consequências.** O Raio-X fica mais lento (uma consulta a mais por fonte) e depende de páginas do Google que mudam;
cada fonte isola a falha e a tela mostra o que não deu. A IA pequena trabalha melhor com fatos curtos e numerados do
que com páginas cruas, e a conferência impede necessidade sem prova.
