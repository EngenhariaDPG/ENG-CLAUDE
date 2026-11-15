# ADR 0027 — Mais fontes no dossiê da empresa e qualquer modelo do Hugging Face (2.24)

**Estado:** aceita (06/11/2026). Continua a exceção da ADR 0026 à regra "até a 3.0 só correções" (ADR 0022),
agora também para a IA local.

**Contexto.** Depois da 2.23 o Denys pediu: "adicione todas essas fontes" (as próximas da ADR 0026: TCE-MG, PNCP,
ANP, Semad, BNDES, PGFN, SIF, Diário de Justiça e redes sociais com login) e, sobre a IA, "aqui só tem modelos
Llama, temos que poder usar mais modelos do Hugging Face".

O acesso a cada fonte foi conferido daqui em 06/11/2026, antes do código:

| Fonte | Como responde | Decisão |
| --- | --- | --- |
| PNCP (licitações ganhas) | API do Compras.gov `3_consultarResultadoItensContratacoes_PNCP_14133` filtra pelo CNPJ do fornecedor (janela de até 365 dias); a API do PNCP dá o objeto da compra | consulta na hora do Raio-X |
| BNDES | CKAN `datastore_search`; indiretas com CNPJ mascarado (`**.*70.910/0001-**`), não automáticas com CNPJ inteiro; o firewall recusa JSON compacto no filtro | consulta na hora, máscara + município |
| Diário de Justiça (DJEN) | API Comunica do PJe por `nomeParte`; de fora do Brasil, 403 do CloudFront | consulta na hora; fora do Brasil fica "bloqueado" |
| PGFN (dívida ativa) | zips trimestrais: FGTS 18 MB, previdenciária 80 MB, não previdenciária 1,4 GB; colunas mudam por sistema | base em lote, só PJ, só as UFs da base da Receita, somada por CNPJ |
| SIF (MAPA) | CSV de 17 MB com texto em UTF-8 estragado | base em lote, um por número de SIF |
| Semad (licenças de MG) | WFS do GeoServer da IDE-Sisema, 20 MB em JSON; CNPJ às vezes arredondado para 6 dígitos | base em lote, guarda o CNPJ inteiro ou o prefixo e confere o município |
| ANP (pontos de abastecimento) | desde 2024 só no sistema SPA, com captcha | link para você abrir (o Eng não burla captcha) |
| TCE-MG | o portal não respondeu daqui (a conexão cai) | link para você abrir; a importação dos licitantes fica para quando der para ver os arquivos do seu computador |
| Instagram | `web_profile_info` dá 429 sem login de fora | com a conta do escritório, no navegador das redes |

**Decisão.**

1. **Fonte por consulta × base em lote.** O que tem API por CNPJ (PNCP, BNDES, DJEN) é consultado a cada Raio-X. O
   que só existe como arquivo inteiro (PGFN, SIF, Semad) é importado em Configurações → Bases públicas, guardado no
   PostgreSQL (migração 0015) e cruzado pelo CNPJ sem internet. As cópias são cache de dado público, refeitas
   inteiras a cada importação numa transação, sem auditoria nem arquivamento (como a Receita).
2. **Risco não é necessidade.** A evidência ganha `risco` (dívida ativa, recuperação judicial, execução fiscal): vai
   para "Atenção", aparece em vermelho, a IA a vê marcada RISCO e a conferência impede que ela sustente necessidade
   ou indique serviço.
3. **Temas novos:** `alimentos` (NR-36, NR-13: SIF, frigorífico, laticínio, amônia) e `licitacoes` (Lei 14.133:
   quem licita precisa de atestado, ART e laudo na habilitação). Os serviços do catálogo marcam esses temas como os
   outros.
4. **Redes sociais com a conta do escritório.** Um perfil de navegador só para as redes (`navegador_redes`); você entra
   uma vez pelo botão em Configurações → Campanhas (abre o Edge/Chrome com janela) e liga a opção. Só leitura, uma
   empresa por vez, um minuto entre perfis, só no Raio-X pedido por você; a primeira verificação ou bloqueio para a
   leitura. O que vira evidência: seguidores, posts, data do último post, categoria, bio e legendas com tema.
5. **LGPD.** Do DJEN o Eng guarda contagem de processos, tribunal, se a empresa é ré e os assuntos que aparecem
   (acidente, insalubridade…), nunca o texto nem nomes. Da PGFN, do SIF e da Semad, só pessoa jurídica.
6. **Modelos da IA.** A lista fixa vira 12 modelos conferidos (Llama, Qwen, Gemma, Phi, Mistral; todos Q4_K_M,
   abertos) e qualquer GGUF do Hugging Face: busca (`/api/models?filter=gguf`), lista de arquivos do repositório
   (`/tree/main`, sem `mmproj` e sem arquivo em partes) e "Adicionar", que confere o arquivo e o guarda em
   `ia.modelos_hf`; depois é o mesmo "Baixar e instalar". Funciona com qualquer modelo de instrução porque o Eng monta
   a conversa com o modelo de chat de dentro do GGUF e prende a resposta à gramática JSON. A recomendação por
   hardware continua nos Llama (testados nas campanhas); os outros ficam à escolha.

**Consequências.** O Raio-X faz mais consultas (PNCP pode levar alguns segundos por ano consultado). As bases em lote
ocupam pouco (dezenas de MB no banco). DJEN, Instagram e Facebook só foram testados com respostas de exemplo: a
primeira validação real é no computador do escritório. TCE-MG continua como link.
