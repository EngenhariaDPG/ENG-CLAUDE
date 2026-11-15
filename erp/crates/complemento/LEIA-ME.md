# Contrato com os complementos (Eng ERP)

O **contrato v1** entre o Eng ERP e os complementos dele (ADR 0041), usado pelos dois lados.

| O quê | Onde |
| --- | --- |
| Mensagens | `src/mensagem.rs`: `Pedido { id, cmd, args }` → `Resposta { id, ok \| erro }`, uma linha JSON cada, pela entrada e saída padrão do complemento; o primeiro pedido é `iniciar` (conexão do banco, versão do ERP e do contrato) |
| Origens | `src/origem.rs`: o que o ERP manda cobrar (`parcela:<id>`, `os:<id>`, com o cliente, o vencimento, o valor e o % retido) em `fin_sincronizar`, e a situação que volta em `fin_situacao_origens` |
| Pacote assinado | `src/manifesto.rs`: `manifesto.json` (nome, versão, contrato, executável, telas e o SHA-256 de cada arquivo) e `manifesto.sig` (Ed25519 do manifesto, em hexadecimal); `conferir` (o ERP, antes de ligar) e `assinar` (quem publica) |
| Chave pública | `CHAVE_PUBLICA` em `src/lib.rs`. A privada fica fora do repositório, com o Denys (o build lê de `ENG_CHAVE_COMPLEMENTOS`) |
| Ferramenta | `eng-erp-assinar gerar-chave <arquivo>` e `eng-erp-assinar assinar <pasta> <chave> <nome> <versão> <executável> [js [css]]` |
| Versão do contrato | `CONTRATO` (1). Sobe só quando um lado precisar de algo que o outro não entende; o ERP recusa complemento de outra versão e diz quem atualizar |
