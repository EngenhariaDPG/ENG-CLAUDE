//! # eng-erp-nucleo
//!
//! O núcleo do **Eng ERP** (ADR 0040): junta os módulos do ERP e entrega às telas uma porta só,
//! [`App::chamar`]. Faz o que nenhum módulo faz sozinho:
//!
//! - liga o PostgreSQL embutido do ERP (porta e banco próprios, ver
//!   [`eng_protocolo::identidade::ERP`]) e aplica as migrações de `erp/migrations` ([`banco`]);
//! - guarda a configuração (`%APPDATA%\eng-erp\eng-erp.toml`) e a IA local, que aproveita o
//!   modelo já baixado pelo Eng Comercial;
//! - registra os comandos de cada módulo ([`comandos::registro`]) e gera os tipos das telas.
//!
//! | Parte | Arquivo |
//! | --- | --- |
//! | o programa em execução | [`app`] |
//! | banco: migrações e áreas | [`banco`] |
//! | quem é dono de quê | [`modulos`] |
//! | comandos (registro e os do núcleo) | [`comandos`] |
//! | complementos (o Financeiro, ADR 0041) | [`complementos`] |
//!
//! Regras de código (as mesmas do Comercial): regra de negócio só nos módulos (`erp/crates/<módulo>`),
//! SQL só nos repositórios, toda gravação auditada na mesma transação, nada é apagado.

pub mod app;
pub mod banco;
pub mod comandos;
pub mod complementos;
pub mod modulos;
pub mod prumo;

pub use app::App;
pub use eng_plataforma::erro::{Erro, Resultado};

/// Versão do Eng ERP (a do núcleo; os outros crates do ERP andam juntos).
pub const VERSAO: &str = env!("CARGO_PKG_VERSION");

/// Escolhe a identidade do Eng ERP para este processo (pastas, portas e banco próprios). Os
/// executáveis do ERP chamam isto antes de qualquer outra coisa.
pub fn usar_identidade_do_erp() {
    eng_protocolo::identidade::definir(eng_protocolo::identidade::ERP);
}
