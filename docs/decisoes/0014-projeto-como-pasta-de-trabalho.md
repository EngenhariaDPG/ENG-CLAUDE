# ADR 0014 — O projeto como pasta de trabalho: modelos, lista de documentos, GRD e fases (2.4)

**Estado:** aceita (15/10/2026), implementada na 2.4.0 (não validada no Windows real).

**Contexto.** Na 2.2 os documentos eram anexos soltos (ligados a empresa, projeto, OS ou equipamento). O Denys quer
outra coisa: **todo documento pertence a um projeto**, e o projeto já nasce com os modelos do serviço — um plano de
rigging traz o DWG do plano, a planilha de cálculo de patolamento e a ART. E, para projetos novos (máquina,
climatização), o que um escritório de projeto usa: lista de documentos, situação de cada revisão, guia de remessa ao
cliente e fases ligadas ao faturamento. Conversas de 15/10/2026.

**Decisões do Denys.**

1. **Pasta do projeto** (escolhida entre "pasta do projeto" e "abrir cópia temporária"): o Eng cria
   `Documentos\Eng\Projetos\<código> - <título>` e copia para lá os modelos, renomeados com o código do documento.
   O trabalho é feito nessa pasta, com o AutoCAD, o Excel etc.
2. **Modelos pelo serviço do catálogo** (escolhido entre "pelo serviço" e "por tipo de projeto"): cada serviço tem os
   seus modelos (arquivo de partida, categoria, título, fase). Projeto com o serviço recebe os modelos.
3. **Para projetos novos** (confirmado: "é exatamente isso"): lista de documentos (LD) com código
   `PJ-2026-0003-DE-001`; situação das revisões; **GRD** (guia de remessa) com a resposta do cliente; **fases**
   (estudo preliminar → anteprojeto → básico → executivo → as built) ligadas às parcelas.

**Como ficou.**

- **Categoria ganha sigla** (DE, MC, ART…; o usuário define) — vai no código. Novas categorias de fábrica: Desenho,
  Memorial descritivo, Lista de materiais, Especificação técnica.
- **Serviços do projeto** (`projeto_servico`): os da proposta aceita, das OS, do contrato e os escolhidos ao criar o
  projeto à mão. Quando o projeto ganha serviço (aceite, contrato, OS, criação), o Eng **prepara** o projeto: cada
  modelo ainda não usado vira um documento da LD (em elaboração, sem revisão) e o arquivo-modelo é copiado para a
  pasta. Idempotente ("Trazer modelos" refaz o que falta). **Nunca apaga nem sobrescreve** arquivo da pasta.
- **Emitir revisão**: o Eng pega na pasta os arquivos que começam com o código do documento (o DWG e o PDF, por
  exemplo; travas e temporários do AutoCAD/Office ficam de fora), guarda no cofre como a próxima revisão (R00, R01…)
  com a **finalidade** (para comentário, para aprovação, para construção, as built, informativo). Os arquivos
  continuam na pasta — a pasta é do usuário, o cofre é o histórico (e é ele que vai no backup).
- **Situação do documento**: em elaboração → emitido → aprovado / aprovado com comentários / reprovado (pela resposta
  na GRD, se a revisão respondida é a mais nova); cancelado (sai da LD sem sumir). Revisão nova volta a "emitido".
- **GRD** (`GRD-2026-0001`): documentos emitidos do projeto (vai a revisão mais nova de cada um), destinatário, meio;
  página para imprimir/salvar em PDF; resposta por documento. A guia fica "respondida" quando todos têm resposta.
- **Fases** (`projeto_fase`): as dos modelos entram sozinhas; o usuário acrescenta, dá o valor da parcela e a
  previsão. Concluir pede os documentos da fase aprovados (ou confirmação) e **fatura a parcela uma vez só**.
- **Todo documento novo tem projeto** (o informado ou o do vínculo ao projeto/OS); os de antes da 2.4 ganharam o
  projeto pelo vínculo na migração 0006; os que não tinham ficam marcados "sem projeto" até o usuário escolher.
- **ART da lista sem número continua pendência** ("A ART está na lista mas ainda sem número").

**Consequências.** Migração 0006 (`modelo_documento`, `grd`, `grd_item` na área `documentos`; `projeto_servico`,
`projeto_fase` e `projeto.pasta` em `projetos`). Código em `entregaveis.rs`. A pasta dos projetos fica dentro da
pasta de arquivos do Eng (Configurações → Sistema), padrão `Documentos\Eng`.
