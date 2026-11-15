//! # eng-assistente
//!
//! Prumo: o assistente na IA local, que só opera por ferramentas que viram comandos.
//!
//! Crate de domínio da arquitetura 3.0 (etapa 5 da ADR 0022): só depende de crates de baixo
//! (`eng-plataforma` e os módulos que ele usa); quem junta tudo é o `eng-core`.

pub mod assistente;
pub mod comandos;
