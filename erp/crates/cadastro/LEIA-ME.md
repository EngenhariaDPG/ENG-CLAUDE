# Cadastro (Eng ERP)

O que o ERP sabe da própria empresa, dos clientes e fornecedores, e quanto custa a hora.

| O quê | Onde |
| --- | --- |
| Área no banco | `cadastro` |
| Tabelas | `empresa` (uma linha só), `parceiro` (clientes e fornecedores), `contato`, `custo_hora` |
| Comandos | `empresa_ver`, `empresa_salvar`; `parceiro_listar`, `parceiro_ver`, `parceiro_salvar`, `parceiro_arquivar`, `parceiro_consultar_cnpj`; `custo_hora_listar`, `custo_hora_salvar`, `custo_hora_arquivar` |
| Regras da empresa | `src/empresa/modelo.rs` (`conferir`): CNPJ, UF e e-mail válidos; anexo do Simples só no Simples (III ou V); ISS de 2 % a 5 % |
| Regras de clientes e fornecedores | `src/parceiro/modelo.rs` (`conferir`): nome e papel obrigatórios; CNPJ na empresa e CPF na pessoa conferidos pelos dígitos; CEP com 8 números; contato vazio sai, contato com dados precisa de nome; um principal só. O mesmo documento não se repete entre os ativos (serviço e índice no banco) |
| Consulta do CNPJ | `parceiro::consultar_cnpj` usa `eng_sistema::cnpj` (BrasilAPI → Minha Receita → CNPJá → CNPJ.ws) e devolve o cadastro sugerido; não grava |
| Conta do custo da hora | `src/custo_hora/modelo.rs` (`conferir`): a própria é custo do mês ÷ horas vendidas (1 a 744), no centavo; a de terceiro é o valor cobrado. Um padrão só (o primeiro cadastrado vira o padrão) |
| Contatos | a lista do cadastro manda: os que saem são arquivados, nunca apagados (`Parceiros::gravar_contatos`) |
| Avisos que emite | auditoria de `empresa`, `parceiro` e `custo_hora` (`criar`, `editar`, `arquivar`, `desarquivar`) |
