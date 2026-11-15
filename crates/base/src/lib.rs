//! # eng-base
//!
//! Módulo Base: cadastros que validam os dados (setores, CNAE, municípios), calendário de dias úteis,
//! telefones e e-mails, CNPJ, empresas e contatos, agenda de tarefas, dados do escritório e importação.
//!
//! Crate de domínio da arquitetura 3.0 (etapa 5 da ADR 0022): só depende de crates de baixo
//! (`eng-plataforma` e os módulos que ele usa); quem junta tudo é o `eng-core`.

// `enum_texto!` (enums de estado gravados como texto) vem da plataforma.
#[macro_use]
extern crate eng_plataforma;

pub mod agenda;
pub mod cadastros;
pub mod calendario;
/// Consulta de CNPJ (na base comum, `eng_sistema::cnpj`, desde o Eng ERP 0.2).
pub use eng_sistema::cnpj;
pub mod comandos;
pub mod contato;
pub mod empresa;
pub mod escritorio;
pub mod importar;
