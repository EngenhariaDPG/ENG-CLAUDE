//! # eng-erp-documentos
//!
//! O módulo **Documentos** (GED) do Eng ERP (ADR 0046, versão 1.1): ART, laudos, projetos,
//! memoriais, contratos assinados, certificados, licenças, notas e fotos, de quem forem — a própria
//! empresa, um cliente ou fornecedor, um contrato, uma OS ou um orçamento.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | os tipos, a ficha conferida, a situação pela validade, casar o pedido com o anexado |
//! | repositório | [`repositorio`] | todo o SQL ([`repositorio::Documentos`]) |
//! | serviço | [`servico`] | listar, ver, painel, gravar a ficha, anexar (revisão), arquivar, abrir |
//! | pendentes | [`pendentes`] | o que os serviços do contrato, da OS ou do orçamento pedem e ainda falta |
//! | comandos | [`comandos`] | a porta das telas (`documento_*`) |
//!
//! Regras: cada arquivo novo é uma **revisão** (a anterior fica; a maior é a que vale); o arquivo
//! fica no cofre (fora do banco, entra no backup) e a revisão guarda só o SHA-256; nada é apagado
//! (o documento é arquivado); toda gravação é auditada na mesma transação. A validade avisa 30 dias
//! antes (vencendo) e depois (vencido), no Início e na lista.

pub mod comandos;
pub mod modelo;
pub mod pendentes;
pub mod repositorio;
pub mod servico;
