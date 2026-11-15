# ADR 0046 — Documentos (GED) no Eng ERP 1.1

**Situação:** aceita (2026-11-15). Pedido do Denys: "então implementa isso pra mim, isso é de extrema importância"
(gestão documental: anexar ART, projetos, laudos e contratos assinados).

## Decisão

1. **Um módulo novo, `documento`** (crate `eng-erp-documentos`, migração `0007_documentos.sql`, schema `documento`,
   tabelas `documento` e `revisao`, comandos `documento_*`). Ele só **lê** as outras áreas (cliente, contrato, OS,
   orçamento) para mostrar de quem é o documento e o que os serviços pedem; não grava nelas.
2. **A ficha:** tipo (ART, laudo, projeto, memorial, relatório, plano, contrato assinado, certificado, licença, nota,
   foto, outro), título, número, emissão, **vale até** e **de quem é** — a própria empresa, um cliente ou fornecedor,
   um contrato, uma OS ou um orçamento (`alvo` + `alvo_id`; o banco garante que a empresa não tem id e os outros têm).
   Dá para cadastrar a ficha sem o arquivo (o número da ART antes do PDF).
3. **O arquivo vai para o cofre** (`eng_sistema::arquivos`: fora do banco, um por conteúdo pelo SHA-256, entra no
   backup, extensões de programa recusadas). A revisão guarda o SHA-256, o nome original, a extensão e o tamanho.
   Cada arquivo novo é uma **revisão** (1, 2, 3…; a maior vale); a antiga nunca é apagada nem trocada.
4. **No programa instalado o arquivo vai pelo caminho** (a janela do Windows escolhe; sem limite prático de tamanho,
   até os 300 MB do cofre); **no navegador, em base64**, até 100 MB (o servidor local aceita corpo até 140 MB).
5. **Abrir:** "Ver" mostra PDF e imagem dentro do ERP; "Abrir" copia a revisão com o nome original para a pasta
   temporária e abre no programa padrão (`eng_sistema::abrir::arquivo`, que recusa programas e atalhos); "Mostrar na
   pasta" abre o Explorador nela. O arquivo do cofre não é tocado.
6. **Validade:** "vence em breve" 30 dias antes, "vencido" depois — na lista (os que vencem primeiro no alto), no
   card do Início (`documento_painel`) e no Prumo (`listar_documentos`, `documentos_vencendo`).
7. **O que falta:** os itens do contrato e do orçamento já trazem do catálogo os documentos que o serviço **gera** ou
   **exige** e se exige ART. O quadro Documentos do contrato, da OS e do orçamento casa cada pedido com um documento
   anexado (pelo tipo ou pelo título, sem acento) e mostra ✓ ou ○ com "Anexar". No contrato contam os documentos dele e
   das suas OS; na OS, os dela, do contrato e do orçamento; no orçamento, a opção aceita (ou todas antes do aceite).
8. **Nada se apaga:** o documento é arquivado (sai das listas e dos avisos e deixa de atender o que falta) e pode
   voltar. Toda gravação é auditada na mesma transação (`criar`, `editar`, `revisao_N`, `arquivar`, `desarquivar`).

## Fora (por enquanto)

Versão do arquivo por check-in/check-out, OCR de PDF escaneado, assinatura digital, pastas próprias e permissões por
pessoa (o ERP ainda é de um usuário) e o envio do documento ao cliente por um portal.
