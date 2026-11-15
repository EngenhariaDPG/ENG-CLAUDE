//! # eng-erp-financeiro
//!
//! O complemento **Financeiro** do Eng ERP (ADR 0041, versão 1.0): um programa sem janela que o ERP
//! liga, com o banco no schema `financeiro` e as telas que abrem dentro do ERP.
//!
//! | Parte | Arquivo | O quê |
//! | --- | --- | --- |
//! | modelo | [`modelo`] | títulos, baixas, contas, categorias, despesas fixas e as regras de cada um |
//! | fluxo | [`fluxo`] | o fluxo de caixa mês a mês e os meses das despesas fixas |
//! | banco | [`banco`] | a conexão (só o schema `financeiro`) e as migrações próprias |
//! | repositório | [`repositorio`] | todo o SQL |
//! | serviço | [`servico`] | títulos: lançar, baixar, estornar, cancelar, painel, fluxo |
//! | cadastros | [`cadastros`] | contas, categorias e despesas fixas |
//! | sincronia | [`sincronia`] | as origens que o ERP manda cobrar e a situação delas; as despesas fixas |
//! | comandos | [`comandos`] | os comandos `fin_*` e o atendimento dos pedidos do ERP |
//!
//! Regras fiscais (impostos do regime, retenções com data de início), conciliação OFX, DRE e o pacote
//! do contador chegam no Financeiro 1.1: mudar lei é atualizar só este complemento.

pub mod banco;
pub mod cadastros;
pub mod comandos;
pub mod fluxo;
pub mod modelo;
pub mod repositorio;
pub mod servico;
pub mod sincronia;

/// A versão do complemento.
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
