# Pontos a pontas e revisão das telas (Playwright, dados fictícios)

Os testes de navegador que fecham cada versão do ERP. Rodam contra os programas de verdade servindo no navegador
(`eng serve` e `eng-erp serve`), cada um com o seu banco; os caminhos usam `/tmp/claude-0/e2e8` e `/tmp/claude-0/e2e9`
(ajuste no topo de cada arquivo).

| Arquivo | O quê |
| --- | --- |
| `subir.sh`, `zerar.sh` | sobem o Eng CRM (`:8788`, integração `:8794`) e o ERP (`:8799`); `zerar` apaga os dois bancos antes |
| `crm_e_erp.py` | 0.7: venda e "Orçar no ERP" no CRM, ligar no ERP, caixa de entrada, avisos de volta, Eng Gestão |
| `ia_falsa.py` | uma IA falsa compatível com a API da OpenAI (porta 8797), para `[ia] url_externa` no `eng-erp.toml` |
| `ia_no_erp.py` | 0.8: Prumo, sugerir itens e apresentação, resumo do contrato, relato da OS, ler nota XML e PDF |
| `revisao.py` | 0.9: todas as telas, as abas do Financeiro e os menus em 1366 e 1920 — erro de página e de console, texto cortado ou quebrado, rolagem de lado; prints em `revisao/` |
| `modais.py` | 0.9: os formulários em janela, com a mesma checagem |
| `projetos.py` | 1.2: projeto pela ficha do cliente, cronograma na tela, linha de base, ligar o orçamento, documentos, despesa pelo Financeiro 1.3, situação, Início |
| `fase3.py` | 1.5 (acabamento, fase 3): os doze requisitos `[F3-R01]`…`[F3-R12]` na tela — cabeçalho, barra de etapas, histórico, ficha do cliente, aviso de repetido, Resumo do projeto, leitura fora do rascunho, caminho, as seis abas do Financeiro e as contas na engrenagem. Rode no ERP zerado (`so-erp.sh`); o `modais.py` usa os dados dele |
| `fase4.py` | CRM 2.43 (acabamento, fase 4): os oito requisitos `[F4-R01]`…`[F4-R08]` na tela — Hoje com uma lista, números sem repetir, sininho e tela inicial, oportunidade e proposta no molde de ficha, empresa e campanha, funil em 1366, números que abrem a lista. Rode no CRM zerado (`zerar.sh`) |
| `fase5.py` | ERP 1.6 + CRM 2.44 (acabamento, fase 5): o ERP dono do catálogo e do preço — catálogo só para ler no CRM e a conferência, "Orçar no Eng ERP" e o orçamento de lá na oportunidade, contratos do ERP na carteira, empresa vinda do CRM e os atalhos "Abrir no Eng ERP / CRM". Rode com `ENG_PASTA_OUTRO=/tmp/claude-0/e2e8/outro bash zerar.sh` (o atalho abre um script que anota a rota) |
| `fase5.py` | ERP 1.6 + CRM 2.44 (acabamento, fase 5): o ERP dono do catálogo e do preço: catálogo só para ler no CRM e a conferência, "Orçar no Eng ERP" e o orçamento de lá na oportunidade, contratos do ERP na carteira, empresa vinda do CRM e os atalhos "Abrir no Eng ERP / CRM". Rode com `ENG_PASTA_OUTRO=/tmp/claude-0/e2e8/outro bash zerar.sh` (o atalho abre um script que anota a rota) |
| `so-erp.sh`, `documentos.py` | 1.1: sobe só o ERP zerado; documentos — novo com arquivo, ver, revisão, o que falta no contrato, cliente, Início, busca, filtro, arquivar |

Os dados são fictícios (LGPD): Condomínio Exemplo, CNPJ 98.765.432/0001-98, Fornecedora Exemplo etc.
