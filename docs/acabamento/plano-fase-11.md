# Plano da fase 11 — modelos de checklist e de relatório

Requisitos em `fase-11.md` (F11-R01 a F11-R06). Este arquivo diz como fazer, em que ordem, e o que já foi feito.

## Etapas

| Etapa | O que | Requisitos | Situação | Commit |
| --- | --- | --- | --- | --- |
| A | `inspecao-base`: o formato da pergunta (conformidade, medição, sim ou não, lista, texto), a resposta automática, o "informado", as assinaturas da inspeção | F11-R01 | feita | b7776b0 |
| B | ERP: os modelos de checklist (banco, regras, comandos), o modelo no tipo, a inspeção nova pelo modelo, o logo do cliente | F11-R02, F11-R04 | a fazer | — |
| C | `inspecao-base::pdf`: o relatório pelos blocos do modelo, as imagens, as assinaturas (a prévia vem na etapa D) | F11-R03, F11-R04 | feita | b7776b0 |
| D | ERP, telas: "Modelos de checklist" (as perguntas e o relatório com a prévia), a biblioteca de imagens, o modelo no tipo, o logo na ficha do cliente | F11-R02 a F11-R04 | a fazer | — |
| E | Eng Campo: os modelos na sincronia, os formatos, a foto obrigatória, as assinaturas com o dedo, o PDF pelo modelo | F11-R05 | a fazer | — |
| F | Os modelos prontos por norma | F11-R06 | a fazer | — |
| G | Entrega: ERP 1.13.0, Eng Campo 1.3.0, testes, `fase11.py`, instalador e APK | todos | a fazer | — |

## Decisões técnicas

- **O formato fica na própria pergunta** (`DefinicaoItem`, com `serde(flatten)` no `ItemChecklist` e no
  `ItemRespondido`): o JSON antigo (`{id, texto}`) continua valendo e a inspeção leva o formato junto, porque os itens
  respondidos viram o checklist do equipamento (F8-R04).
- **A resposta continua sendo a conformidade** (conforme, não conforme, não se aplica) e ganha "informado" (a lista e
  o texto). A medição e o sim ou não calculam a conformidade pelo valor: a pendência continua nascendo só do "não
  conforme".
- **As assinaturas são imagens PNG no cofre**, como as fotos (o SHA-256), com o nome e o cargo. Nenhum CPF.
- **O relatório é uma lista de blocos** guardada no modelo (JSON). O mesmo desenhador em Rust faz o PDF no ERP, na
  prévia e no celular. Sem modelo, o relatório sai com os blocos padrão, iguais ao relatório de hoje.
- **As fontes são as do PDF** (Helvetica, Times e Courier): todo leitor de PDF tem, e o arquivo não embute fonte.

## Como retomar

Leia `fase-11.md`, este plano e o `LEIA-ME.md` do acabamento. Siga a próxima etapa da tabela.
