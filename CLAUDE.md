# Instruções para o Claude

As instruções deste repositório estão em `AGENTS.md`: leia antes de mexer.

Enquanto houver uma fase do acabamento "em andamento" (`docs/acabamento/`, ADR 0049):

1. Leia `docs/acabamento/LEIA-ME.md` e o arquivo da fase em andamento antes de qualquer mudança em tela ou comando.
2. Faça só o que os requisitos aceitos da fase dizem. Coisa nova vira requisito "proposto" e espera o Denys.
3. Ponha o código do requisito no nome do teste (`[F3-R01]`) e na mensagem do commit.
4. Rode `python3 tools/rastreio.py --conferir` antes de cada commit e `--entrega <fase>` antes do instalador.
