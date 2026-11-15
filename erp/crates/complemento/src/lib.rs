//! # eng-erp-complemento
//!
//! O **contrato v1** entre o Eng ERP e os complementos dele (ADR 0041), usado pelos dois lados:
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | mensagens | [`mensagem`] | `Pedido` e `Resposta` (uma linha JSON cada, pela entrada e saída padrão) e o `iniciar` |
//! | origens | [`origem`] | o que o ERP manda cobrar (parcelas e OS a faturar) e a situação que o complemento devolve |
//! | manifesto | [`manifesto`] | o pacote assinado: conferir (ERP) e assinar (quem publica) |
//!
//! A ferramenta `eng-erp-assinar` (em `src/bin`) gera o par de chaves e assina a pasta do complemento.

pub mod manifesto;
pub mod mensagem;
pub mod origem;

/// A versão do contrato que este ERP fala. Sobe só quando um lado precisar de algo que o outro não
/// entende; o ERP recusa complemento de outra versão (e diz qual).
pub const CONTRATO: u32 = 1;

/// A chave pública que confere a assinatura dos complementos (Ed25519). A privada fica com o Denys,
/// fora do repositório: sem ela não sai pacote que este ERP aceite. Hex:
/// `fbde17942df3c65053db5ff5efeffda54976d3edc33a7105f02eb5ef22decbc5`.
pub const CHAVE_PUBLICA: [u8; 32] = [
    251, 222, 23, 148, 45, 243, 198, 80, 83, 219, 95, 245, 239, 239, 253, 165, 73, 118, 211, 237,
    195, 58, 113, 5, 240, 46, 181, 239, 34, 222, 203, 197,
];
