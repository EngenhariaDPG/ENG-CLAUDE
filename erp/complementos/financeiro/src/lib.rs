//! # eng-erp-financeiro
//!
//! O complemento **Financeiro** do Eng ERP (ADR 0041): um programa sem janela que o ERP liga, com o
//! banco no schema `financeiro` e as telas que abrem dentro do ERP.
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
//! | fiscal | [`fiscal`] | (1.1) regime, Simples, tributos e retenções como tabelas com data de início; a apuração |
//! | conciliação | [`conciliacao`] | (1.1) o extrato OFX e a ligação de cada lançamento a uma baixa |
//! | relatórios | [`relatorios`] | (1.1) o DRE gerencial e a cobrança dos atrasados |
//! | anexos | [`anexos`] | (1.1) a nota fiscal e outros documentos anexados ao título |
//! | contador | [`contador`] | (1.1) o pacote mensal para o contador (pasta e .zip) |
//! | comandos | [`comandos`] | os comandos `fin_*` e o atendimento dos pedidos do ERP |
//!
//! Lei nova não pede programa novo: as regras fiscais são dados com data de início, que o usuário
//! cadastra na tela (ver [`fiscal`]).

pub mod anexos;
pub mod banco;
pub mod cadastros;
pub mod comandos;
pub mod conciliacao;
pub mod contador;
pub mod fiscal;
pub mod fluxo;
pub mod modelo;
pub mod relatorios;
pub mod repositorio;
pub mod servico;
pub mod sincronia;

/// A versão do complemento.
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
