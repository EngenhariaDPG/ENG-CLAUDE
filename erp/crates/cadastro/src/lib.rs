//! # eng-erp-cadastro
//!
//! O módulo **Cadastro** do Eng ERP (ADR 0040):
//!
//! - [`empresa`]: os dados da própria empresa (0.1);
//! - [`parceiro`]: clientes e fornecedores, com os contatos e a consulta do CNPJ (0.2);
//! - [`custo_hora`]: o seu custo da hora e o de quem você contrata (0.2).
//!
//! Como todo módulo do Eng: regra no modelo, SQL só no repositório, comandos em [`comandos`]
//! (genéricos no contexto do servidor, registrados pelo núcleo do ERP).

pub mod comandos;
pub mod custo_hora;
pub mod empresa;
pub mod mapa;
pub mod parceiro;
