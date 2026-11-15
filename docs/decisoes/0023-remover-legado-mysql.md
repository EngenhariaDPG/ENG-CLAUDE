# ADR 0023 — Remoção do legado MySQL (importador da 1.6)

**Estado:** aceita (28/10/2026), implementada na 2.13.1.

**Contexto.** A 1.7 trocou o MySQL pelo PostgreSQL (ADR 0010) e trouxe um importador que, na primeira abertura, ligava
o MySQL embutido da 1.6 e copiava os dados. O Denys: "hoje ele tem um módulo legado para importar uma base de dados que
nunca existiu; só comecei a usar depois do PostgreSQL". Nenhuma instalação em uso veio da 1.6, e o legado custava:
740 linhas no núcleo (`servidor_mysql.rs`, `importar_mysql.rs`), o driver MySQL do sqlx compilado em toda versão, as
migrações da 1.6, ferramentas de conversão, um passo na abertura do banco, um comando na API e na CLI e um aviso em
Configurações.

**Decisão.** Sai tudo o que só servia para vir da 1.6: importador, MySQL embutido, `migrations-mysql/`, a feature
`mysql` do sqlx, `tools/gerar_esquema_pg.py` e `tools/returning.py`, o comando `sistema_importar_mysql`
(`eng db importar-mysql`), os campos `motor` e `legado_mysql` da configuração e o teste de importação. Um `eng.toml`
antigo com esses campos continua abrindo (são ignorados). O instalador apaga `$INSTDIR\mysql` (programas do MySQL da
1.6, se houver); dados em `%LOCALAPPDATA%\Eng` não são tocados.

**Consequências.** Quem estiver na 1.6 precisa passar por uma versão 1.7 a 2.13.0 antes (cenário que não existe hoje).
A ADR 0004 (MySQL embutido) e a parte de importação da ADR 0010 ficam como histórico.
