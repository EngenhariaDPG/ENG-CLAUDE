//! # eng-sistema
//!
//! Infraestrutura do Eng Servidor: configuração, PostgreSQL embutido (conexão, migrações, processo), registro
//! de módulos, disco, IA local, navegador sem janela, componentes de terceiros, cofre de arquivos e
//! manutenção (backup, atualização, diagnóstico).
//!
//! Crate de domínio da arquitetura 3.0 (etapa 5 da ADR 0022): só depende de crates de baixo
//! (`eng-plataforma` e os módulos que ele usa); quem junta tudo é o `eng-core`.

pub mod abrir;
pub mod arquivos;
pub mod cnpj;
pub mod comandos;
pub mod componentes;
pub mod config;
pub mod contexto;
pub mod db;
pub mod disco;
pub mod ia;
pub mod manutencao;
pub mod modulos;
pub mod navegador;
pub mod painel_ia;
pub mod parametros;
#[cfg(windows)]
pub mod processo_restrito;
pub mod rede;
pub mod servidor_postgres;

/// Versão do Eng (a mesma em todos os crates do workspace).
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");
