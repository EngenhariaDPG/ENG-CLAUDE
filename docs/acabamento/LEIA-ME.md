# Acabamento dos programas — especificação das fases 3 a 7

Esta pasta define o que fazer em cada fase do acabamento (ADR 0049) e como fazer.
O plano para leitura está no documento "Eng — plano do acabamento". O que vale é esta pasta.

## 1. Arquivos

| Arquivo | Conteúdo |
| --- | --- |
| `LEIA-ME.md` | As regras de escrita, o glossário e o ciclo de uma fase. |
| `fase-3.md` a `fase-12.md` | Os requisitos de cada fase. |
| `tools/rastreio.py` | A conferência automática. |

## 2. Regras de escrita

Os requisitos usam as regras do ASD-STE100 (Simplified Technical English), adaptadas ao português.
O ASD-STE100 é uma norma para o inglês. Aqui valem as regras dele que não dependem da língua.

1. Escreva uma instrução em cada frase.
2. Comece cada instrução com um verbo no imperativo.
3. Escreva frases de instrução com no máximo 20 palavras.
4. Escreva frases de descrição com no máximo 25 palavras.
5. Escreva parágrafos com no máximo 6 frases.
6. Use a voz ativa. Diga quem faz a ação.
7. Use um só termo para cada coisa. O termo certo está no glossário (seção 3).
8. Não use palavras vagas. A lista das palavras proibidas está em `tools/rastreio.py`.
9. Use uma lista numerada quando a ordem dos passos é importante.
10. Escreva o que conferir de cada requisito. Um requisito sem conferência não está completo.

A conferência automática verifica as regras 3, 4, 5, 7 e 8. As outras ficam para a revisão de quem escreve.

## 3. Glossário

Use estes termos. Não use os termos da coluna "Não use".

| Termo | Significado | Não use |
| --- | --- | --- |
| ficha | A tela de uma coisa só (um cliente, um projeto, um orçamento). | página de detalhe, cadastro (para a tela) |
| lista | A tela com várias coisas do mesmo tipo. | grade, relação |
| situação | O estado de uma coisa (rascunho, enviado, ativo). | status (no texto da tela) |
| cliente | A empresa ou pessoa que compra. | parceiro (no texto da tela) |
| barra de etapas | A linha com as situações em ordem, com a atual em destaque. | linha do tempo, stepper |
| caminho | A linha no alto da ficha: Clientes › cliente › projeto › item. | breadcrumb, trilha |
| ação principal | O único botão em destaque da ficha ou da lista. | botão primário |
| menu de ações | O botão "…" com as ações menos usadas. | menu de contexto |
| engrenagem | O botão que abre as Configurações. | menu de sistema |
| Hoje | A tela inicial com o que precisa de você. | Início, painel inicial |
| molde | Um componente comum que várias telas usam. | template, layout |

## 4. Formato de um requisito

Cada requisito tem um código, uma frase de requisito, os passos de "Como fazer" e o "Como conferir".

```
### F3-R01 — Título curto

**Requisito:** uma ou duas frases de descrição.

**Como fazer:**
1. Passo no imperativo.

**Como conferir:** o teste ou o ponta a ponta que tem o código do requisito.
```

O código tem a forma `F<fase>-R<número>`. Um requisito nunca muda de código. Um requisito que sai fica no arquivo
com a situação "retirado" e o motivo.

## 5. O ciclo de uma fase

1. Mude a situação da fase para "em andamento" no alto do arquivo dela. Escreva o commit de início.
2. Leia todos os requisitos da fase antes de começar.
3. Faça só o que os requisitos dizem.
4. Escreva um teste para cada requisito. Coloque o código do requisito no nome do teste, por exemplo `[F3-R01]`.
5. Cite o código do requisito em cada commit da fase. Um commit fora da fase cita `[fora da fase: motivo]`.
6. Rode `python3 tools/rastreio.py --conferir` antes de cada commit.
7. Rode `python3 tools/rastreio.py --entrega 3` antes de gerar o instalador.
8. Mude a situação da fase para "feita" e entregue.

## 6. Quando a fase precisa mudar

O Denys decide o que entra na fase. Siga estes passos quando aparecer uma coisa nova:

1. Escreva o requisito novo no arquivo da fase com a situação "proposto".
2. Pergunte ao Denys.
3. Mude a situação para "aceito" só depois da resposta dele.

A conferência recusa um teste com o código de um requisito "proposto" ou que não existe.

## 7. O que a conferência recusa

| Situação | Comando que recusa |
| --- | --- |
| Frase longa, palavra proibida ou termo fora do glossário nos requisitos | `--conferir` |
| Teste que cita um requisito que não existe, que está "proposto" ou "retirado" | `--conferir` |
| Mais de uma fase "em andamento" | `--conferir` |
| Commit da fase em andamento sem código de requisito | `--conferir` |
| Fase "feita" com requisito sem teste | `--conferir` |
| Requisito aceito da fase sem teste | `--entrega <fase>` |

A integração contínua (`.github/workflows/ci.yml`) roda `--conferir` em cada envio ao GitHub. O gancho
`scripts/hooks/commit-msg` recusa o commit da fase sem o código do requisito. Ligue o gancho uma vez em cada clone com
`git config core.hooksPath scripts/hooks`.
