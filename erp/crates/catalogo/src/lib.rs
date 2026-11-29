//! # eng-erp-catalogo
//!
//! O módulo **Catálogo** do Eng ERP (ADR 0040, versão 0.2): os serviços que se repetem
//! ([`servico`]), cada um com o checklist da execução, os documentos que gera ou exige e a
//! composição padrão de custo. O orçamento (0.3) parte daqui e a ordem de serviço (0.5) traz o
//! checklist daqui.
//!
//! Lê o valor de cada custo da hora no módulo Cadastro (`eng-erp-cadastro`); ninguém do Cadastro
//! depende do Catálogo.

pub mod comandos;
pub mod servico;
/// Os preços de referência do SINAPI (fase 10, F10-R07).
pub mod sinapi;
